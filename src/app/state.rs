use crate::config::schema::Config;
use crate::providers::registry::ProviderRegistry;
use crate::resilience::breaker::CircuitBreakerState;
use crate::resilience::health::ProviderHealthState;
use crate::router::engine::RouteEngine;
use arc_swap::ArcSwap;
use axum::extract::FromRef;
use dashmap::DashMap;
use moka::future::Cache;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tokio::sync::{Mutex, broadcast, watch};

/// UI session cookie lifetime (24 hours).
pub const UI_SESSION_TTL_SECS: i64 = 86_400;

#[derive(Debug, Clone)]
pub struct PendingTraceEvent {
    pub request_id: String,
    pub event_type: String,
    pub provider_id: Option<String>,
    pub model_id: Option<String>,
    pub outcome: Option<String>,
    pub latency_ms: Option<i64>,
    pub details_json: String,
}

#[derive(Debug, Clone)]
pub struct ContextFailureHint {
    pub prompt_size_hint: usize,
    pub expires_at: i64,
}

/// Shared application state, accessible from all route handlers and background tasks.
#[derive(Clone)]
pub struct AppState {
    /// Immutable boot configuration.
    pub boot_config: Arc<Config>,

    pub(crate) learning: Arc<crate::router::learning::Learner>,
    pub(crate) config_write: Arc<tokio::sync::Mutex<()>>,
    /// Hot-reloadable effective runtime config.
    pub runtime_config: Arc<ArcSwap<Config>>,

    /// Path to the boot configuration file (for saving overrides).
    pub boot_config_file: PathBuf,

    /// SQLite connection pool.
    pub db: SqlitePool,

    /// Shared HTTP client for outbound requests.
    pub http_client: reqwest::Client,

    /// Provider adapter registry.
    pub provider_registry: Arc<ProviderRegistry>,

    /// Route planning engine (wrapped in RwLock for hot-reload).
    pub route_engine: Arc<RwLock<RouteEngine>>,

    /// Buffered per-request trace events flushed in one transaction on request completion.
    pub pending_trace_events: Arc<DashMap<String, Vec<PendingTraceEvent>>>,

    /// Serializes model discovery persistence so SQLite's single-writer queue
    /// stays outside individual SQL statements.
    pub discovery_write_lock: Arc<Mutex<()>>,

    /// Per-provider health state.
    pub health_states: Arc<DashMap<String, ProviderHealthState>>,

    /// Per-provider circuit breaker state.
    pub breaker_states: Arc<DashMap<String, CircuitBreakerState>>,

    /// Per provider/model hints for request-shape failures that should be
    /// skipped for equal-or-larger prompts without marking the provider bad.
    pub context_failure_hints: Arc<DashMap<String, ContextFailureHint>>,

    /// Per provider/model hints for streaming attempts that repeatedly fail to
    /// produce any content for a prompt shape.
    pub stream_silence_hints: Arc<DashMap<String, ContextFailureHint>>,

    /// Per provider/model hints for short-lived upstream model capacity limits.
    pub route_rate_limit_hints: Arc<DashMap<String, ContextFailureHint>>,

    /// Short-lived deduplication state for repeated authentication warnings.
    pub auth_warning_hints: Arc<DashMap<String, i64>>,

    /// In-memory UI browser sessions for optional cookie auth.
    pub ui_sessions: Arc<DashMap<String, i64>>,

    /// Debounced `project_api_keys.last_used_at` updates (key_prefix -> RFC3339/SQLite timestamp).
    pub pending_key_last_used: Arc<DashMap<String, String>>,

    /// Precomputed policy revision hash for `config.routing.agent`, refreshed on config reload.
    pub agent_policy_revision: Arc<ArcSwap<String>>,

    /// Cached UI/admin `get_all_models` catalog projection (invalidated on discovery/model/config changes).
    pub all_models_cache: Arc<Cache<(), Arc<Vec<serde_json::Value>>>>,

    /// Per-request project context captured after client key authentication.
    /// Accounting removes entries when the request reaches a terminal state.
    pub request_projects: Arc<DashMap<String, crate::projects::ClientProjectContext>>,

    /// Broadcast channel for live log events (UI streaming).
    /// Wrapped in Option so shutdown can take-and-drop the sender to close
    /// the channel, which breaks the SSE circular dependency during drain.
    pub log_tx: Arc<std::sync::Mutex<Option<broadcast::Sender<String>>>>,

    /// Keeps the non-blocking file log worker alive and flushes it on shutdown.
    pub log_file_guard: Arc<std::sync::Mutex<Option<tracing_appender::non_blocking::WorkerGuard>>>,

    /// Broadcast channel for health events (UI streaming).
    pub health_event_tx: broadcast::Sender<String>,

    /// Watch channel for config snapshot updates.
    pub config_watch_tx: watch::Sender<Arc<Config>>,
    pub config_watch_rx: watch::Receiver<Arc<Config>>,

    /// Shutdown signal.
    pub shutdown_tx: tokio::sync::watch::Sender<bool>,
    pub shutdown_rx: tokio::sync::watch::Receiver<bool>,

    /// JoinHandles for background tasks, drained and awaited during graceful shutdown.
    pub background_handles: Arc<std::sync::Mutex<Vec<tokio::task::JoinHandle<()>>>>,

    /// Start time for uptime tracking.
    pub start_time: std::time::Instant,

    /// Process-local subtask affinity. Restart clears pins.
    pub affinity: Arc<crate::router::affinity::AffinityStore>,

    /// Exact classifier-decision cache. Raw prompts are not stored.
    pub classifier_cache: Cache<String, crate::router::classifier::CachedClassification>,

    /// In-flight classifier admission. There is no waiting queue.
    pub classifier_admission: Arc<crate::router::classifier::ClassifierAdmission>,

    /// Paid adaptive/classifier spend reservations.
    pub budget_ledger: Arc<crate::usage::reservations::BudgetLedger>,
}

impl AppState {
    /// Create a new AppState with the given configuration and database pool.
    /// `log_tx` should be created before tracing is initialized so the broadcast
    /// layer can forward events into the same channel.
    pub fn new(
        config: Config,
        db: SqlitePool,
        config_path: PathBuf,
        log_tx: broadcast::Sender<String>,
    ) -> Self {
        let config = Arc::new(config);
        let (config_watch_tx, config_watch_rx) = watch::channel(Arc::clone(&config));
        let (shutdown_tx, shutdown_rx) = tokio::sync::watch::channel(false);
        let (health_event_tx, _health_event_rx) = broadcast::channel(256);

        let http_client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_millis(
                config.server.request_timeout_ms,
            ))
            .connect_timeout(std::time::Duration::from_secs(10))
            .tcp_nodelay(true)
            .pool_max_idle_per_host(32)
            .pool_idle_timeout(std::time::Duration::from_secs(90))
            .build()
            .expect("Failed to build HTTP client");

        let agent_policy_revision = Arc::new(ArcSwap::from_pointee(
            crate::router::task_policy::policy_revision(
                &serde_json::to_string(&config.routing.agent).unwrap_or_default(),
            ),
        ));

        let provider_registry = Arc::new(ProviderRegistry::new());
        let route_engine = Arc::new(RwLock::new(RouteEngine::new(
            Arc::clone(&provider_registry),
            Arc::clone(&config),
        )));

        Self {
            boot_config: Arc::clone(&config),
            learning: Default::default(),
            config_write: Default::default(),
            runtime_config: Arc::new(ArcSwap::new(Arc::clone(&config))),
            boot_config_file: config_path,
            db,
            http_client,
            provider_registry,
            route_engine,
            pending_trace_events: Arc::new(DashMap::new()),
            discovery_write_lock: Arc::new(Mutex::new(())),
            health_states: Arc::new(DashMap::new()),
            breaker_states: Arc::new(DashMap::new()),
            context_failure_hints: Arc::new(DashMap::new()),
            stream_silence_hints: Arc::new(DashMap::new()),
            route_rate_limit_hints: Arc::new(DashMap::new()),
            auth_warning_hints: Arc::new(DashMap::new()),
            ui_sessions: Arc::new(DashMap::new()),
            pending_key_last_used: Arc::new(DashMap::new()),
            agent_policy_revision,
            all_models_cache: Arc::new(
                Cache::builder()
                    .max_capacity(1)
                    .time_to_live(std::time::Duration::from_secs(30))
                    .build(),
            ),
            request_projects: Arc::new(DashMap::new()),
            log_tx: Arc::new(std::sync::Mutex::new(Some(log_tx))),
            log_file_guard: Arc::new(std::sync::Mutex::new(None)),
            health_event_tx,
            config_watch_tx,
            config_watch_rx,
            shutdown_tx,
            shutdown_rx,
            background_handles: Arc::new(std::sync::Mutex::new(Vec::new())),
            start_time: std::time::Instant::now(),
            affinity: Arc::new(crate::router::affinity::AffinityStore::new()),
            classifier_cache: Cache::builder()
                .max_capacity(config.routing.agent.classifier.cache_capacity.max(1))
                .time_to_live(std::time::Duration::from_secs(
                    config.routing.agent.classifier.cache_ttl_seconds.max(1),
                ))
                .build(),
            classifier_admission: Arc::new(crate::router::classifier::ClassifierAdmission::new()),
            budget_ledger: Arc::new(crate::usage::reservations::BudgetLedger::new()),
        }
    }

    /// Return the current effective config.
    pub fn config(&self) -> Arc<Config> {
        self.runtime_config.load_full()
    }

    /// Recompute cached config-derived metadata (called after updating `runtime_config`).
    pub fn refresh_config_derived_caches(&self, config: &Config) {
        let rev = crate::router::task_policy::policy_revision(
            &serde_json::to_string(&config.routing.agent).unwrap_or_default(),
        );
        self.agent_policy_revision.store(Arc::new(rev));
        self.all_models_cache.invalidate_all();
    }

    /// Evict expired entries from bounded in-memory hint and session maps.
    pub fn sweep_expired_caches(&self) {
        let now = chrono::Utc::now().timestamp();
        self.ui_sessions
            .retain(|_, created_at| now.saturating_sub(*created_at) < UI_SESSION_TTL_SECS);
        self.context_failure_hints
            .retain(|_, hint| hint.expires_at > now);
        self.stream_silence_hints
            .retain(|_, hint| hint.expires_at > now);
        self.route_rate_limit_hints
            .retain(|_, hint| hint.expires_at > now);
        self.auth_warning_hints
            .retain(|_, last_seen| now.saturating_sub(*last_seen) < 300);
    }

    /// Flush buffered trace events for a single request in one SQLite transaction.
    pub async fn flush_request_traces(&self, request_id: &str) {
        let Some((_, events)) = self.pending_trace_events.remove(request_id) else {
            return;
        };
        if events.is_empty() {
            return;
        }
        if let Ok(mut tx) = self.db.begin().await {
            for ev in events {
                let _ = sqlx::query(
                    "INSERT INTO request_trace_events
                     (request_id, event_type, provider_id, model_id, outcome, latency_ms, details_json)
                     VALUES (?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&ev.request_id)
                .bind(&ev.event_type)
                .bind(ev.provider_id.as_deref())
                .bind(ev.model_id.as_deref())
                .bind(ev.outcome.as_deref())
                .bind(ev.latency_ms)
                .bind(&ev.details_json)
                .execute(&mut *tx)
                .await;
            }
            let _ = tx.commit().await;
        }
    }

    /// Flush all buffered trace events across all requests in a single transaction.
    pub async fn flush_all_traces(&self) {
        let keys: Vec<String> = self
            .pending_trace_events
            .iter()
            .map(|entry| entry.key().clone())
            .collect();
        if keys.is_empty() {
            return;
        }
        let mut all_events = Vec::new();
        for key in keys {
            if let Some((_, mut events)) = self.pending_trace_events.remove(&key) {
                all_events.append(&mut events);
            }
        }
        if all_events.is_empty() {
            return;
        }
        if let Ok(mut tx) = self.db.begin().await {
            for ev in all_events {
                let _ = sqlx::query(
                    "INSERT INTO request_trace_events
                     (request_id, event_type, provider_id, model_id, outcome, latency_ms, details_json)
                     VALUES (?, ?, ?, ?, ?, ?, ?)",
                )
                .bind(&ev.request_id)
                .bind(&ev.event_type)
                .bind(ev.provider_id.as_deref())
                .bind(ev.model_id.as_deref())
                .bind(ev.outcome.as_deref())
                .bind(ev.latency_ms)
                .bind(&ev.details_json)
                .execute(&mut *tx)
                .await;
            }
            let _ = tx.commit().await;
        }
    }

    /// Flush any debounced `project_api_keys.last_used_at` timestamps to SQLite in one transaction.
    pub async fn flush_pending_key_last_used(&self) {
        let keys: Vec<String> = self
            .pending_key_last_used
            .iter()
            .map(|entry| entry.key().clone())
            .collect();
        if keys.is_empty() {
            return;
        }
        let mut updates = Vec::with_capacity(keys.len());
        for key in keys {
            if let Some((prefix, ts)) = self.pending_key_last_used.remove(&key) {
                updates.push((prefix, ts));
            }
        }
        if updates.is_empty() {
            return;
        }
        if let Ok(mut tx) = self.db.begin().await {
            for (prefix, ts) in updates {
                let _ = sqlx::query(
                    "UPDATE project_api_keys SET last_used_at = ? WHERE key_prefix = ?",
                )
                .bind(&ts)
                .bind(&prefix)
                .execute(&mut *tx)
                .await;
            }
            let _ = tx.commit().await;
        }
    }
}

impl FromRef<AppState> for SqlitePool {
    fn from_ref(state: &AppState) -> Self {
        state.db.clone()
    }
}
