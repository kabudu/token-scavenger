use crate::app::state::AppState;
use crate::config::loader::load_config;
use crate::config::overrides;
use crate::config::schema::Config;
use crate::db::models as db_models;
use axum::Router;
use axum::http::{HeaderName, HeaderValue, Method, header};
use axum::middleware::from_fn_with_state;
use sqlx::SqlitePool;
use std::path::Path;
use tokio::net::TcpListener;
use tower_http::cors::{AllowOrigin, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;

/// Application startup result.
pub struct StartupResult {
    pub state: AppState,
    pub router: Router,
    pub listener: TcpListener,
}

/// Parse CLI args, load config, initialize the database, build AppState, create the router,
/// and bind the HTTP listener. Returns a fully prepared `StartupResult`.
pub async fn startup(config_path: &Path) -> Result<StartupResult, Box<dyn std::error::Error>> {
    // 1. Load and validate config
    let mut config: Config = load_config(config_path)?;

    // 1b. Merge any runtime overrides saved from a previous session
    if let Some(overrides) = overrides::load_runtime_overrides(config_path) {
        info!("Merging runtime overrides from previous session");
        // Merge providers from overrides (file config is the base, overrides add/update)
        for ov_provider in &overrides.providers {
            if let Some(existing) = config.providers.iter_mut().find(|p| p.id == ov_provider.id) {
                *existing = ov_provider.clone();
            } else {
                config.providers.push(ov_provider.clone());
            }
        }
        config.server = overrides.server;
        config.database = overrides.database;
        config.logging = overrides.logging;
        config.metrics = overrides.metrics;
        config.security = overrides.security;
        config.retention = overrides.retention;
        config.updates = overrides.updates;
        config.routing = overrides.routing;
        config.resilience = overrides.resilience;
        info!("Runtime overrides merged successfully");
    }

    info!(
        "Config loaded from {}: server.bind={}, providers={}",
        config_path.display(),
        config.server.bind,
        config.providers.len()
    );

    // 2. Create log broadcast channel (must come before tracing init so the layer can hold the sender)
    let (log_tx, _log_rx) = tokio::sync::broadcast::channel::<String>(1024);

    // 3. Initialize tracing (installs BroadcastLayer so UI stream receives log events)
    let log_file_guard = init_tracing(&config, log_tx.clone());
    info!("Tracing initialized");

    // 4. Open SQLite and run migrations
    let db: SqlitePool =
        db_models::init_db_with_pool_size(&config.database.path, config.database.max_connections)
            .await?;
    info!("Database initialized at {}", config.database.path);

    // 5. Build AppState (hand over the pre-created log_tx)
    let state = AppState::new(config, db, config_path.to_path_buf(), log_tx);
    *state.log_file_guard.lock().unwrap() = log_file_guard;
    info!("AppState created");

    // 5. Load DB-persisted config overrides before building runtime registries.
    load_db_config_overrides(&state).await;

    // 5b. Seed provider rows from the effective config so discovered models can
    //     satisfy the models.provider_id foreign key on a fresh database.
    seed_configured_providers(&state.db, &state.config().providers).await;
    info!("Configured providers seeded");

    // 5c. Seed curated model catalog so routing can find baseline models
    //     before the first discovery cycle completes.
    crate::discovery::curated::seed_curated_models(&state.db).await;
    info!("Curated models seeded");

    // 5d. Seed built-in smart model groups. Operator-edited groups win because
    //     this uses INSERT OR IGNORE rather than overwriting existing rows.
    crate::discovery::model_intelligence::seed_smart_model_groups(&state.db).await;
    info!("Smart model groups seeded");

    // 6. Initialize the provider registry from effective config
    state.provider_registry.init_from_config(&state).await;
    info!("Provider registry initialized");

    // 7. Build the Axum router
    let router = build_router(state.clone());

    // 8. Bind the HTTP listener
    let addr = state.config().server.bind.clone();
    let listener = TcpListener::bind(&addr).await?;
    info!("HTTP listener bound to {}", addr);

    if let Err(error) = state.budget_ledger.ensure_seeded(&state.db).await {
        tracing::error!(%error, "paid adaptive admission will stay blocked until spend reservations can be reconciled");
    }

    // 9. Start background tasks (these run in spawned tasks, so .await is not needed)
    spawn_background_tasks(state.clone());

    // 10. Perform initial provider discovery
    let state_for_disc = state.clone();
    let disc_handle = tokio::spawn(async move {
        let mut shutdown_rx = state_for_disc.shutdown_rx.clone();
        tokio::select! {
            _ = crate::discovery::refresh::refresh_all(&state_for_disc) => {
                info!("Initial provider discovery complete");
            }
            _ = shutdown_rx.changed() => {
                info!("Initial provider discovery cancelled by shutdown");
            }
        }
    });
    state.background_handles.lock().unwrap().push(disc_handle);

    Ok(StartupResult {
        state,
        router,
        listener,
    })
}

/// Load DB-persisted mutable operator state and merge with file config.
async fn load_db_config_overrides(state: &AppState) {
    let db = &state.db;

    // Load provider states from DB
    if let Ok(rows) = sqlx::query_as::<_, (String, bool, i32)>(
        "SELECT provider_id, enabled, priority FROM providers",
    )
    .fetch_all(db)
    .await
    {
        let mut config = (*state.runtime_config.load_full()).clone();
        let row_count = rows.len();
        for (pid, enabled, priority) in rows {
            if let Some(provider) = config.providers.iter_mut().find(|p| p.id == pid) {
                provider.enabled = enabled;
            }
            let _ = priority;
        }
        let config = std::sync::Arc::new(config);
        state.runtime_config.store(config.clone());
        state.refresh_config_derived_caches(&config);
        let _ = state.config_watch_tx.send(config);
        info!("Loaded {} provider overrides from DB", row_count);
    }

    // Load model states from DB
    if let Ok(rows) = sqlx::query_as::<_, (String, String, bool)>(
        "SELECT provider_id, upstream_model_id, enabled FROM models",
    )
    .fetch_all(db)
    .await
    {
        let row_count = rows.len();
        info!("Loaded {} model records from DB", row_count);
    }

    info!("DB config overrides applied");
}

async fn seed_configured_providers(
    db: &SqlitePool,
    providers: &[crate::config::schema::ProviderConfig],
) {
    let Ok(mut tx) = db.begin().await else {
        return;
    };
    for provider in providers {
        if let Err(error) = sqlx::query(
            "INSERT INTO providers (provider_id, display_name, enabled, base_url, free_only)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT(provider_id) DO UPDATE SET
                 display_name = excluded.display_name,
                 enabled = excluded.enabled,
                 base_url = excluded.base_url,
                 free_only = excluded.free_only",
        )
        .bind(&provider.id)
        .bind(&provider.id)
        .bind(provider.enabled)
        .bind(provider.base_url.as_deref())
        .bind(provider.free_only)
        .execute(&mut *tx)
        .await
        {
            tracing::warn!(
                provider = %provider.id,
                %error,
                "Failed to seed configured provider"
            );
        }
    }
    let _ = tx.commit().await;
}

/// Spawn background task loops.
fn spawn_background_tasks(base_state: AppState) {
    let s = base_state.clone();
    let handle = tokio::spawn(async move {
        loop {
            let mut shutdown_rx = s.shutdown_rx.clone();
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(30)) => {
                    s.affinity.sweep();
                    s.sweep_expired_caches();
                    s.flush_pending_key_last_used().await;
                    s.flush_all_traces().await;
                    crate::metrics::prometheus::record_affinity_sessions(s.affinity.live_scopes());
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() { break; }
                }
            }
        }
        info!("Affinity sweep loop stopped");
    });
    base_state.background_handles.lock().unwrap().push(handle);

    // Discovery refresh loop
    let s = base_state.clone();
    let handle = tokio::spawn(async move {
        let interval = s.config().resilience.health_probe_interval_secs * 6;
        loop {
            let mut shutdown_rx = s.shutdown_rx.clone();
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(interval)) => {
                    crate::discovery::refresh::refresh_all(&s).await;
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() { break; }
                }
            }
        }
        info!("Discovery refresh loop stopped");
    });
    base_state.background_handles.lock().unwrap().push(handle);

    // Health probe loop
    let s = base_state.clone();
    let handle = tokio::spawn(async move {
        let interval = s.config().resilience.health_probe_interval_secs;
        loop {
            let mut shutdown_rx = s.shutdown_rx.clone();
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(interval)) => {
                    use futures::StreamExt;
                    let provider_ids: Vec<String> = s
                        .config()
                        .providers
                        .iter()
                        .filter(|p| p.enabled)
                        .map(|p| p.id.clone())
                        .collect();
                    let state_ref = &s;
                    futures::stream::iter(provider_ids)
                        .for_each_concurrent(8, |provider_id| async move {
                            crate::resilience::health::probe_provider(state_ref, &provider_id).await;
                        })
                        .await;
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() { break; }
                }
            }
        }
        info!("Health probe loop stopped");
    });
    base_state.background_handles.lock().unwrap().push(handle);

    // Circuit breaker decay/reset loop
    let s = base_state.clone();
    let cooldown = base_state.config().resilience.breaker_cooldown_secs;
    let handle = tokio::spawn(async move {
        loop {
            let mut shutdown_rx = s.shutdown_rx.clone();
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(cooldown)) => {
                    crate::resilience::health::recover_open_breakers(&s).await;
                }
                _ = shutdown_rx.changed() => { if *shutdown_rx.borrow() { break; } }
            }
        }
        info!("Breaker decay loop stopped");
    });
    base_state.background_handles.lock().unwrap().push(handle);

    // Pricing catalog refresh loop. Runs in the background so startup/readiness
    // are not blocked by provider pricing pages.
    let s = base_state.clone();
    let handle = tokio::spawn(async move {
        let mut shutdown_rx = s.shutdown_rx.clone();
        // Brief stagger so initial pricing refresh does not contend with startup model discovery.
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_secs(2)) => {}
            _ = shutdown_rx.changed() => {
                if *shutdown_rx.borrow() { return; }
            }
        }
        match crate::usage::pricing_catalog::refresh_pricing_sources(&s.db, &s.http_client, false)
            .await
        {
            Ok(_) => info!("Startup pricing catalog refresh complete"),
            Err(error) => tracing::warn!(%error, "Startup pricing catalog refresh failed"),
        }
        loop {
            let mut shutdown_rx = s.shutdown_rx.clone();
            let jitter_secs = rand::random_range(0..900);
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(86_400 + jitter_secs)) => {
                    match crate::usage::pricing_catalog::refresh_pricing_sources(&s.db, &s.http_client, false).await {
                        Ok(_) => info!("Pricing catalog refresh complete"),
                        Err(error) => tracing::warn!(%error, "Pricing catalog refresh failed"),
                    }
                }
                _ = shutdown_rx.changed() => { if *shutdown_rx.borrow() { break; } }
            }
        }
        info!("Pricing catalog refresh loop stopped");
    });
    base_state.background_handles.lock().unwrap().push(handle);

    // Retention cleanup loop
    let s = base_state.clone();
    let handle = tokio::spawn(async move {
        loop {
            let mut shutdown_rx = s.shutdown_rx.clone();
            tokio::select! {
                _ = tokio::time::sleep(std::time::Duration::from_secs(3600)) => {
                    let retention = s.config().retention.clone();
                    let usage_window = format!("-{} days", retention.usage_days);
                    let health_window = format!("-{} days", retention.health_event_days);
                    let audit_window = format!("-{} days", retention.audit_days);
                    let trace_window = format!("-{} days", retention.request_trace_days);
                    let _ = sqlx::query("DELETE FROM usage_events WHERE timestamp < datetime('now', ?)")
                        .bind(&usage_window)
                        .execute(&s.db).await;
                    let _ = sqlx::query("DELETE FROM provider_health_events WHERE recorded_at < datetime('now', ?)")
                        .bind(&health_window)
                        .execute(&s.db).await;
                    let _ = sqlx::query("DELETE FROM config_audit_log WHERE created_at < datetime('now', ?)")
                        .bind(&audit_window)
                        .execute(&s.db).await;
                    let _ = sqlx::query("DELETE FROM request_trace_events WHERE recorded_at < datetime('now', ?)")
                        .bind(&trace_window)
                        .execute(&s.db).await;
                    info!("Retention cleanup complete");
                }
                _ = shutdown_rx.changed() => { if *shutdown_rx.borrow() { break; } }
            }
        }
        info!("Retention cleanup loop stopped");
    });
    base_state.background_handles.lock().unwrap().push(handle);

    info!("All background tasks started");
}

/// Build the full Axum router with all routes and middleware.
pub fn build_router(state: AppState) -> Router {
    let public = Router::new()
        .route("/healthz", axum::routing::get(crate::api::routes::healthz))
        .route("/readyz", axum::routing::get(crate::api::routes::readyz))
        .route(
            "/ui/app.css",
            axum::routing::get(crate::api::routes::ui_css),
        )
        .route(
            "/ui/logo.png",
            axum::routing::get(crate::api::routes::ui_logo),
        )
        .route(
            "/favicon.ico",
            axum::routing::get(crate::api::routes::favicon),
        )
        .route(
            "/admin/session",
            axum::routing::post(crate::api::routes::admin_session),
        )
        .route(
            "/ui/login",
            axum::routing::get(crate::api::routes::ui_login),
        );

    let protected = Router::new()
        .route("/metrics", axum::routing::get(crate::api::routes::metrics))
        .route(
            "/v1/chat/completions",
            axum::routing::post(crate::api::routes::chat_completions),
        )
        .route(
            "/v1/embeddings",
            axum::routing::post(crate::api::routes::embeddings),
        )
        .route("/v1/models", axum::routing::get(crate::api::routes::models))
        .route("/ui", axum::routing::get(crate::api::routes::ui_index))
        .route(
            "/ui/{*path}",
            axum::routing::get(crate::api::routes::ui_static),
        )
        .route(
            "/admin/providers",
            axum::routing::get(crate::api::routes::admin_providers),
        )
        .route(
            "/admin/mlx/status",
            axum::routing::get(crate::api::routes::admin_mlx_status),
        )
        .route(
            "/admin/whoami",
            axum::routing::get(crate::api::routes::admin_whoami),
        )
        .route(
            "/admin/config",
            axum::routing::get(crate::api::routes::admin_config),
        )
        .route(
            "/admin/models",
            axum::routing::get(crate::api::routes::admin_models),
        )
        .route(
            "/admin/usage/series",
            axum::routing::get(crate::api::routes::admin_usage_series),
        )
        .route(
            "/admin/logs/stream",
            axum::routing::get(crate::api::routes::admin_logs_stream),
        )
        .route(
            "/admin/health/events",
            axum::routing::get(crate::api::routes::admin_health_events),
        )
        .route(
            "/admin/route-plan",
            axum::routing::get(crate::api::routes::admin_route_plan),
        )
        .route(
            "/admin/route-plan/preview",
            axum::routing::post(crate::api::routes::admin_route_plan_preview),
        )
        .route(
            "/admin/audit",
            axum::routing::get(crate::api::routes::admin_audit),
        )
        .route(
            "/admin/projects",
            axum::routing::get(crate::api::routes::admin_projects)
                .post(crate::api::routes::admin_project_create),
        )
        .route(
            "/admin/projects/{project_id}",
            axum::routing::put(crate::api::routes::admin_project_update)
                .delete(crate::api::routes::admin_project_delete),
        )
        .route(
            "/admin/projects/{project_id}/keys",
            axum::routing::post(crate::api::routes::admin_project_issue_key),
        )
        .route(
            "/admin/projects/{project_id}/keys/{key_prefix}",
            axum::routing::delete(crate::api::routes::admin_project_revoke_key),
        )
        .route(
            "/admin/projects/{project_id}/usage",
            axum::routing::get(crate::api::routes::admin_project_usage),
        )
        .route(
            "/admin/projects/{project_id}/export.csv",
            axum::routing::get(crate::api::routes::admin_project_export),
        )
        .route(
            "/admin/projects/{project_id}/diagnostics/bundle",
            axum::routing::get(crate::api::routes::admin_project_diagnostic_bundle),
        )
        // Admin POST routes (mutations)
        .route(
            "/admin/providers/discovery/refresh",
            axum::routing::post(crate::api::routes::admin_discovery_refresh),
        )
        .route(
            "/admin/providers/{id}/test",
            axum::routing::post(crate::api::routes::admin_provider_test),
        )
        .route(
            "/admin/config",
            axum::routing::put(crate::api::routes::admin_config_save),
        )
        .route(
            "/admin/extraction/learning",
            axum::routing::post(crate::api::routes::learning),
        )
        .route(
            "/admin/config/rollback",
            axum::routing::post(crate::api::routes::admin_config_rollback),
        )
        .route(
            "/admin/model-groups",
            axum::routing::get(crate::api::routes::admin_model_groups_list),
        )
        .route(
            "/admin/model-groups/{name}",
            axum::routing::delete(crate::api::routes::admin_delete_model_group),
        )
        .route(
            "/admin/analytics/dashboard",
            axum::routing::get(crate::api::routes::admin_analytics_dashboard),
        )
        .route(
            "/admin/analytics/traffic",
            axum::routing::get(crate::api::routes::admin_analytics_traffic),
        )
        .route(
            "/admin/analytics/distribution",
            axum::routing::get(crate::api::routes::admin_analytics_distribution),
        )
        .route(
            "/admin/analytics/summary",
            axum::routing::get(crate::api::routes::admin_analytics_summary),
        )
        .route(
            "/admin/analytics/metrics",
            axum::routing::get(crate::api::routes::admin_analytics_metrics),
        )
        .route(
            "/admin/observability/summary",
            axum::routing::get(crate::api::routes::admin_observability_summary),
        )
        .route(
            "/admin/request-traces",
            axum::routing::get(crate::api::routes::admin_request_traces),
        )
        .route(
            "/admin/request-traces/{request_id}",
            axum::routing::get(crate::api::routes::admin_request_trace),
        )
        .route(
            "/admin/incidents",
            axum::routing::get(crate::api::routes::admin_incidents),
        )
        .route(
            "/admin/diagnostics/bundle",
            axum::routing::get(crate::api::routes::admin_diagnostic_bundle),
        )
        .route(
            "/admin/pricing",
            axum::routing::get(crate::api::routes::admin_pricing),
        )
        .route(
            "/admin/pricing/refresh",
            axum::routing::post(crate::api::routes::admin_pricing_refresh),
        )
        .route(
            "/admin/pricing/backfill",
            axum::routing::post(crate::api::routes::admin_pricing_backfill),
        )
        .route(
            "/admin/update/check",
            axum::routing::get(crate::api::routes::admin_update_check),
        )
        .route(
            "/admin/update/apply",
            axum::routing::post(crate::api::routes::admin_update_apply),
        )
        .layer(from_fn_with_state(
            state.clone(),
            crate::api::auth::auth_middleware,
        ));

    public
        .merge(protected)
        .layer(tower_http::compression::CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(from_fn_with_state(
            state.clone(),
            crate::api::middleware::system_stream_middleware,
        ))
        .layer(axum::middleware::from_fn(
            crate::api::middleware::request_id_middleware,
        ))
        .layer(cors_layer(&state.config()))
        .with_state(state)
}

fn cors_layer(config: &Config) -> CorsLayer {
    let mut layer = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-request-id"),
            HeaderName::from_static("x-ts-session"),
            HeaderName::from_static("x-ts-subtask"),
            HeaderName::from_static("x-ts-task-type"),
            HeaderName::from_static("x-ts-tier"),
            HeaderName::from_static("x-ts-phase"),
            HeaderName::from_static("x-ts-affinity"),
        ]);

    let origins: Vec<HeaderValue> = config
        .server
        .allowed_cors_origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect();

    if !origins.is_empty() {
        layer = layer.allow_origin(AllowOrigin::list(origins));
    }

    layer
}

/// Initialize the tracing subscriber based on config.
/// Installs a `BroadcastLayer` that forwards every log event into `log_tx`
/// so the browser UI SSE stream receives live log output.
fn init_tracing(
    config: &Config,
    log_tx: tokio::sync::broadcast::Sender<String>,
) -> Option<tracing_appender::non_blocking::WorkerGuard> {
    use crate::util::broadcast_layer::BroadcastLayer;
    use tracing_subscriber::prelude::*;
    use tracing_subscriber::{EnvFilter, fmt};

    let fmt_layer = fmt::layer().with_target(true).with_thread_ids(false);

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&config.logging.level));

    let broadcast = BroadcastLayer::new(log_tx);

    let configured_path = config.logging.file_path.as_deref().map(Path::new);
    let default_directory = Path::new(&config.database.path)
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let log_directory = configured_path
        .and_then(Path::parent)
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(default_directory);
    let log_filename = configured_path
        .and_then(Path::file_name)
        .and_then(|name| name.to_str())
        .unwrap_or("tokenscavenger.log");
    let file_appender = tracing_appender::rolling::Builder::new()
        .rotation(tracing_appender::rolling::Rotation::DAILY)
        .filename_prefix(log_filename)
        .max_log_files(config.logging.max_files.max(1))
        .build(log_directory)
        .map_err(|error| {
            eprintln!(
                "TokenScavenger could not initialize file logging at {}: {error}",
                log_directory.join(log_filename).display()
            );
            error
        })
        .ok();
    let (file_writer, file_guard) = file_appender
        .map(tracing_appender::non_blocking)
        .map_or((None, None), |(writer, guard)| (Some(writer), Some(guard)));
    let file_layer = file_writer.map(|writer| {
        fmt::layer()
            .with_target(true)
            .with_thread_ids(false)
            .with_ansi(false)
            .with_writer(writer)
    });

    tracing_subscriber::registry()
        .with(fmt_layer.with_filter(filter.clone()))
        .with(file_layer.map(|layer| layer.with_filter(filter.clone())))
        .with(broadcast.with_filter(filter))
        .init();
    file_guard
}
