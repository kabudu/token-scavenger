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

    /// Per-provider model catalog cache (provider_id -> cached models JSON).
    pub model_cache: Arc<Cache<String, String>>,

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
            .build()
            .expect("Failed to build HTTP client");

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
            model_cache: Arc::new(Cache::new(10_000)),
            discovery_write_lock: Arc::new(Mutex::new(())),
            health_states: Arc::new(DashMap::new()),
            breaker_states: Arc::new(DashMap::new()),
            context_failure_hints: Arc::new(DashMap::new()),
            stream_silence_hints: Arc::new(DashMap::new()),
            route_rate_limit_hints: Arc::new(DashMap::new()),
            auth_warning_hints: Arc::new(DashMap::new()),
            ui_sessions: Arc::new(DashMap::new()),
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
}

impl FromRef<AppState> for SqlitePool {
    fn from_ref(state: &AppState) -> Self {
        state.db.clone()
    }
}
