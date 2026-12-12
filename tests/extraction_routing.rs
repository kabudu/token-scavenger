//! Public HTTP contract for the generic compiler path and model fallback.

mod common;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::atomic::Ordering;
use tokenscavenger::app::{startup::build_router, state::AppState};
use tokenscavenger::config::schema::{Config, ProviderConfig};
const EXTRACT_INSTRUCTION: &str = "Extract item, units and due as JSON strings.";

const GROUP: &str = "inventory-extract-v1";
const ADMIN: &str = "test-master";
const ALERT: &str = "Warehouse Alert v1\nItem: Café beans\nUnits: 4287\nDue: 2025-01-18";

async fn project(
    client: &reqwest::Client,
    base: &str,
    id: &str,
    allowed: &str,
    limit: u32,
) -> String {
    client
        .post(format!("{base}/admin/projects"))
        .bearer_auth(ADMIN)
        .json(&json!({
            "project_id": id, "display_name": id, "allowed_model_groups": [allowed],
            "max_requests_per_day": limit,
        }))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let issued: Value = client
        .post(format!("{base}/admin/projects/{id}/keys"))
        .bearer_auth(ADMIN)
        .json(&json!({"label": "test"}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    issued["api_key"].as_str().unwrap().to_owned()
}

fn request(alert: &str) -> Value {
    json!({
        "model": GROUP,
        "messages": [
            {"role": "system", "content": EXTRACT_INSTRUCTION},
            {"role": "user", "content": alert}
        ],
        "temperature": 0,
        "response_format": {"type":"json_object"},
    })
}

#[tokio::test]
async fn compiled_extraction_and_fallback_share_public_chat_contract() {
    let _ = tracing_subscriber::fmt().with_test_writer().try_init();
    let mock = common::MockProviderState {
        usage_tokens: (12, 8),
        delay_ms: 120,
        ..Default::default()
    };
    let calls = mock.chat_requests.clone();
    let (upstream, mock_server) = common::start_mock_server(mock).await;
    let db = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::migrate!("src/db/migrations").run(&db).await.unwrap();

    let mut config = Config::default();
    config.server.master_api_key = ADMIN.into();
    config.routing.provider_order = vec!["groq".into()];
    config.resilience.max_retries_per_provider = 0;
    config.providers = vec![ProviderConfig {
        id: "groq".into(),
        enabled: true,
        base_url: Some(format!("{upstream}/v1")),
        api_key: Some("test-key".into()),
        free_only: true,
        discover_models: false,
        embedding_support: Default::default(),
    }];
    let recipe = include_str!("../examples/inventory/recipe-v1.json");
    config.routing.extraction = serde_json::from_value(json!({
        "enabled": true,
        "routes": {
            (GROUP): {
                "project_ids": ["inventory", "blocked"],
                "recipe": {"json":recipe,"sha256":format!("{:x}",Sha256::digest(recipe.as_bytes()))}
            }
        }
    }))
    .unwrap();
    let state = AppState::new(
        config,
        db,
        Default::default(),
        tokio::sync::broadcast::channel(1).0,
    );
    state.provider_registry.init_from_config(&state).await;
    sqlx::query("INSERT INTO providers (provider_id, display_name, enabled, free_only) VALUES ('groq','Groq',1,1)")
        .execute(&state.db).await.unwrap();
    sqlx::query("INSERT INTO models (provider_id, upstream_model_id, public_model_id, enabled, free_tier, supports_chat, supports_json_mode, discovered_at, updated_at) VALUES ('groq','test-model','test-model',1,1,1,1,datetime('now'),datetime('now'))")
        .execute(&state.db).await.unwrap();
    sqlx::query(
        "INSERT INTO model_groups (name, target_json, enabled) VALUES (?, '[\"test-model\"]',1)",
    )
    .bind(GROUP)
    .execute(&state.db)
    .await
    .unwrap();

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let router = build_router(state.clone());
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap();
    let key = project(&client, &base, "inventory", GROUP, 4).await;
    let blocked = project(&client, &base, "blocked", "different-group", 4).await;
    let other = project(&client, &base, "other", GROUP, 4).await;

    let send = |key: &str, id: &str, content: Value| {
        client
            .post(format!("{base}/v1/chat/completions"))
            .bearer_auth(key)
            .header("x-request-id", id)
            .json(&content)
            .send()
    };
    let preview: Value = client
        .post(format!("{base}/admin/route-plan/preview"))
        .bearer_auth(ADMIN)
        .json(&json!({"model": GROUP, "extraction_input": ALERT}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(preview["extraction"]["outcome"], "hit");
    assert!(!preview.to_string().contains("Café"));
    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM request_log")
        .fetch_one(&state.db)
        .await
        .unwrap();
    assert_eq!(before, 0);
    assert_eq!(calls.load(Ordering::Relaxed), 0);

    for (model, input, expected) in [
        (GROUP, "unknown layout", "abstention"),
        ("different-group", ALERT, "bypass"),
    ] {
        let result: Value = client
            .post(format!("{base}/admin/route-plan/preview"))
            .bearer_auth(ADMIN)
            .json(&json!({"model":model,"extraction_input":input}))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(result["extraction"]["outcome"], expected);
    }

    let hit = send(&key, "compiled-hit", request(ALERT)).await.unwrap();
    if !hit.status().is_success() {
        panic!(
            "compiled hit returned {}: {}",
            hit.status(),
            hit.text().await.unwrap()
        );
    }
    assert_eq!(hit.headers()["x-request-id"], "compiled-hit");
    let hit: Value = hit.json().await.unwrap();
    assert_eq!(hit["usage"]["total_tokens"], 0);
    let record: Value =
        serde_json::from_str(hit["choices"][0]["message"]["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        record,
        json!({"item":"Café beans","units":"4287","due":"2025-01-18"})
    );
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let audit: (String, Option<String>, i64) = sqlx::query_as(
        "SELECT project_id, selected_provider_id, (SELECT COUNT(*) FROM usage_events u WHERE u.request_id = r.request_id) FROM request_log r WHERE request_id = 'compiled-hit'",
    ).fetch_one(&state.db).await.unwrap();
    assert_eq!(audit, ("inventory".into(), None, 0));

    assert_eq!(
        send(&blocked, "blocked", request(ALERT))
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let miss = send(
        &key,
        "compiled-miss",
        request(&ALERT.replace("Alert v1", "Alert v2")),
    )
    .await
    .unwrap()
    .error_for_status()
    .unwrap();
    let fallback: Value = miss.json().await.unwrap();
    assert_eq!(fallback["usage"]["total_tokens"], 20);
    assert_eq!(calls.load(Ordering::Relaxed), 1);

    // An allowlisted compiler project can run locally even when policy forbids
    // every upstream. The same restriction must stop a drift fallback.
    let private = project(&client, &base, "private", GROUP, 20).await;
    client
        .put(format!("{base}/admin/projects/private"))
        .bearer_auth(ADMIN)
        .json(&json!({"privacy_profile":"local_only","provider_denylist":["groq"]}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let mut private_routes = (*state.config()).clone();
    private_routes
        .routing
        .extraction
        .routes
        .get_mut(GROUP)
        .unwrap()
        .project_ids
        .push("private".into());
    state
        .runtime_config
        .store(std::sync::Arc::new(private_routes));
    let result: Value = send(&private, "private-hit", request(ALERT))
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(result["usage"]["total_tokens"], 0);
    assert_eq!(
        send(
            &private,
            "private-miss",
            request(&ALERT.replace("Alert v1", "Alert v2"))
        )
        .await
        .unwrap()
        .status(),
        503
    );
    assert_eq!(calls.load(Ordering::Relaxed), 1);

    let mut unsupported = request(ALERT);
    unsupported["max_tokens"] = json!(64);
    send(&key, "unsupported", unsupported)
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 2);

    send(&other, "unbound", request(ALERT))
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 3);

    let mut disabled = (*state.config()).clone();
    disabled.routing.extraction.enabled = false;
    state.runtime_config.store(std::sync::Arc::new(disabled));
    send(&key, "disabled", request(ALERT))
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 4);
    let mut enabled = (*state.config()).clone();
    enabled.routing.extraction.enabled = true;
    state.runtime_config.store(std::sync::Arc::new(enabled));
    assert_eq!(
        send(&key, "limited", request(ALERT))
            .await
            .unwrap()
            .status(),
        429
    );
    assert_eq!(calls.load(Ordering::Relaxed), 4);

    sqlx::query("UPDATE request_log SET latency_ms = 137 WHERE selected_provider_id = 'groq'")
        .execute(&state.db)
        .await
        .unwrap();
    let dashboard = client
        .get(format!("{base}/ui"))
        .bearer_auth(ADMIN)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(
        dashboard.contains("137ms") || dashboard.contains("137 ms"),
        "provider latency should remain visible beside compiled successes"
    );

    let metrics = client
        .get(format!("{base}/metrics"))
        .bearer_auth(ADMIN)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .text()
        .await
        .unwrap();
    for outcome in [
        "hit",
        "template_mismatch",
        "policy_denied",
        "request_limited",
    ] {
        assert!(metrics.contains(&format!(
            "tokenscavenger_extraction_decisions_total{{outcome=\"{outcome}\"}}"
        )));
    }

    let race_key = project(&client, &base, "inventory-race", GROUP, 1).await;
    let mut race_config = (*state.config()).clone();
    race_config
        .routing
        .extraction
        .routes
        .get_mut(GROUP)
        .unwrap()
        .project_ids
        .push("inventory-race".into());
    state.runtime_config.store(std::sync::Arc::new(race_config));
    let (a, b) = tokio::join!(
        send(&race_key, "race-a", request(ALERT)),
        send(&race_key, "race-b", request(ALERT))
    );
    let mut statuses = [a.unwrap().status().as_u16(), b.unwrap().status().as_u16()];
    statuses.sort();
    assert_eq!(statuses, [200, 429]);
    assert_eq!(calls.load(Ordering::Relaxed), 4);

    let events: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT request_id, outcome, details_json FROM request_trace_events WHERE event_type = 'extraction_decision' AND outcome != 'denied' ORDER BY id",
    ).fetch_all(&state.db).await.unwrap();
    assert_eq!(events.len(), 5);
    assert_eq!((&*events[0].0, &*events[0].1), ("compiled-hit", "hit"));
    assert_eq!(
        (&*events[1].0, &*events[1].1),
        ("compiled-miss", "abstention")
    );
    assert!(
        events
            .iter()
            .all(|event| !event.2.contains("Café") && !event.2.contains("4287"))
    );
    let mut deadline_config = (*state.config()).clone();
    deadline_config.server.request_timeout_ms = 60;
    state
        .runtime_config
        .store(std::sync::Arc::new(deadline_config));
    let slow = project(&client, &base, "deadline", GROUP, 10).await;
    let mut bound = (*state.config()).clone();
    bound
        .routing
        .extraction
        .routes
        .get_mut(GROUP)
        .unwrap()
        .project_ids
        .push("deadline".into());
    state.runtime_config.store(std::sync::Arc::new(bound));
    let timeout = send(
        &slow,
        "compiled-timeout",
        request(&ALERT.replace("Alert v1", "Alert v2")),
    )
    .await
    .unwrap();
    assert_eq!(timeout.status(), 504);
    let body: Value = timeout.json().await.unwrap();
    assert_eq!(body["error"]["type"], "timeout_error");
    let audit: (String, i64) = sqlx::query_as(
        "SELECT status, http_status FROM request_log WHERE request_id = 'compiled-timeout'",
    )
    .fetch_one(&state.db)
    .await
    .unwrap();
    assert_eq!(audit, ("extraction_timeout".into(), 504));
    let attempts: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM request_trace_events WHERE request_id = 'compiled-timeout' AND event_type = 'attempt_result'",
    ).fetch_one(&state.db).await.unwrap();
    assert_eq!(attempts, 1);
    // These wire modes continue through ordinary provider routing.
    let mut longest = (*state.config()).clone();
    longest.server.request_timeout_ms = 5000;
    state.runtime_config.store(std::sync::Arc::new(longest));
    let mut stream = request(ALERT);
    stream["stream"] = json!(true);
    let streamed = send(&private, "stream-bypass", stream).await.unwrap();
    assert!(
        streamed.status().is_server_error()
            || streamed.text().await.unwrap().contains("route_exhausted")
    );
    let mut tools_request = request(ALERT);
    tools_request["tools"] =
        json!([{"type":"function","function":{"name":"publish","parameters":{"type":"object"}}}]);
    let tools_reply = send(&private, "tools-bypass", tools_request).await.unwrap();
    assert_eq!(tools_reply.status(), 503);
    let bypass_events: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM request_trace_events WHERE request_id IN ('stream-bypass','tools-bypass') AND event_type = 'extraction_decision'",
    ).fetch_one(&state.db).await.unwrap();
    assert_eq!(bypass_events, 0);

    let mut paid = (*state.config()).clone();
    paid.providers[0].free_only = false;
    state.runtime_config.store(std::sync::Arc::new(paid));
    let before_paid = calls.load(Ordering::Relaxed);
    let denied_paid = send(
        &slow,
        "paid-denied",
        request(&ALERT.replace("Alert v1", "Alert v2")),
    )
    .await
    .unwrap();
    assert_eq!(denied_paid.status(), 503);
    assert_eq!(calls.load(Ordering::Relaxed), before_paid);

    mock_server.abort();
    let _ = mock_server.await;
    let still_local: Value = send(&slow, "upstream-unavailable-hit", request(ALERT))
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(still_local["usage"]["total_tokens"], 0);
    assert_eq!(calls.load(Ordering::Relaxed), before_paid);
    server.abort();
}

#[test]
fn compile_refuses_reused_or_incompatible_holdouts() {
    for holdout in [
        "examples/flights/training.json",
        "examples/inventory/holdout.json",
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_tokenscavenger"))
            .args([
                "extraction",
                "compile",
                "--group",
                "flights",
                "--project",
                "demo",
                "--instruction",
                "Extract flight and seat",
                "--examples",
                "examples/flights/training.json",
                "--holdout",
                holdout,
            ])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}

#[test]
fn holdout_report_rejects_mismatches() {
    let run = |recipe: &std::path::Path| {
        std::process::Command::new(env!("CARGO_BIN_EXE_tokenscavenger"))
            .args([
                "extraction",
                "check",
                "--holdout",
                "examples/inventory/holdout.json",
                "--recipe",
            ])
            .arg(recipe)
            .output()
            .unwrap()
    };
    let valid = run(std::path::Path::new("examples/inventory/recipe-v1.json"));
    assert!(valid.status.success());
    let report: Value = serde_json::from_slice(&valid.stdout).unwrap();
    assert_eq!(report["hits"], 2);
    assert_eq!(report["abstentions"], 4);
    assert_eq!(report["false_accepts"], 0);
    let mut text = include_str!("../examples/inventory/recipe-v1.json").to_owned();
    text = text.replace("Alert v1", "Alert v2");
    let path = std::env::temp_dir().join(format!("ts-holdout-{}.json", uuid::Uuid::new_v4()));
    std::fs::write(&path, text).unwrap();
    let invalid = run(&path);
    std::fs::remove_file(path).unwrap();
    assert!(!invalid.status.success());
    let report: Value = serde_json::from_slice(&invalid.stdout).unwrap();
    assert_eq!(report["false_accepts"], 1);
    assert_eq!(report["mismatches"], 3);
}

#[tokio::test]
async fn synthesis_cli_dry_run_and_model_draft() {
    use axum::{Json, Router, routing::post};
    use std::sync::{Arc, atomic::AtomicU32};

    let calls = Arc::new(AtomicU32::new(0));
    let observed = calls.clone();
    let upstream = Router::new().route(
        "/v1/chat/completions",
        post(move |headers: axum::http::HeaderMap, Json(body): Json<Value>| {
            let observed = observed.clone();
            async move {
                assert_eq!(headers["authorization"], "Bearer mock-synthesis-key");
                assert_eq!(body["model"], "synthesis");
                assert_eq!(body["max_tokens"], 2048);
                let cases: Value = serde_json::from_str(
                    body["messages"][1]["content"].as_str().unwrap(),
                )
                .unwrap();
                assert_eq!(cases.as_array().unwrap().len(), 2);
                observed.fetch_add(1, Ordering::Relaxed);
                Json(json!({"choices":[{"message":{"content":include_str!("../examples/inventory/recipe-v1.json")}}]}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let mock_server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let args = [
        "extraction",
        "propose",
        "--examples",
        "examples/inventory/training.json",
        "--base-url",
        &base,
        "--model",
        "synthesis",
    ];
    let run = |send| {
        let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_tokenscavenger"));
        command
            .args(args)
            .kill_on_drop(true)
            .env("TOKENSCAVENGER_EXTRACTION_API_KEY", "mock-synthesis-key");
        if send {
            command.arg("--send");
        }
        async move {
            tokio::time::timeout(std::time::Duration::from_secs(5), command.output())
                .await
                .unwrap()
                .unwrap()
        }
    };
    let dry = run(false).await;
    assert!(dry.status.success());
    let metadata: Value = serde_json::from_slice(&dry.stdout).unwrap();
    assert_eq!(metadata["examples"], 2);
    assert_eq!(calls.load(Ordering::Relaxed), 0);

    let sent = run(true).await;
    assert!(
        sent.status.success(),
        "{}",
        String::from_utf8_lossy(&sent.stderr)
    );
    let draft = tokenscavenger::router::extraction::CompiledRecipe::compile(&sent.stdout).unwrap();
    assert_eq!(draft.evaluate(ALERT).unwrap()["item"], "Café beans");
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    mock_server.abort();
}

#[tokio::test]
async fn binary_reads_recipe_and_falls_back_after_template_change_and_restart() {
    let mock = common::MockProviderState {
        extract_labels: true,
        usage_tokens: (9, 3),
        ..Default::default()
    };
    let calls = mock.chat_requests.clone();
    let (upstream, mock_server) = common::start_mock_server(mock).await;
    struct TestDir(std::path::PathBuf);
    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let dir = TestDir(std::env::temp_dir().join(format!("ts-compiler-{}", uuid::Uuid::new_v4())));
    std::fs::create_dir(&dir.0).unwrap();
    let db_path = dir.0.join("test.sqlite");
    let pool = tokenscavenger::db::models::init_db_with_pool_size(db_path.to_str().unwrap(), 2)
        .await
        .unwrap();
    sqlx::query("INSERT INTO model_groups (name, target_json, enabled) VALUES (?, '[\"openai/gpt-oss-20b\"]',1)")
        .bind(GROUP).execute(&pool).await.unwrap();
    sqlx::query("INSERT INTO model_groups (name, target_json, enabled) SELECT 'flights',target_json,1 FROM model_groups WHERE name=?").bind(GROUP).execute(&pool).await.unwrap();
    for group in ["stock-live", "travel-live"] {
        sqlx::query("INSERT INTO model_groups (name,target_json,enabled) SELECT ?,target_json,1 FROM model_groups WHERE name=?").bind(group).bind(GROUP).execute(&pool).await.unwrap();
    }
    pool.close().await;

    let reservation = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = reservation.local_addr().unwrap();
    drop(reservation);
    let base = format!("http://{address}");
    let config_path = dir.0.join("config.toml");
    let mut config = Config::default();
    config.server.bind = address.to_string();
    config.database.max_connections = 8;
    config.server.master_api_key = ADMIN.into();
    config.database.path = db_path.to_string_lossy().into_owned();
    config.routing.provider_order = vec!["groq".into()];
    config.resilience.max_retries_per_provider = 0;
    config.providers = vec![ProviderConfig {
        id: "groq".into(),
        enabled: true,
        base_url: Some(format!("{upstream}/v1")),
        api_key: Some("test-key".into()),
        free_only: true,
        discover_models: false,
        embedding_support: Default::default(),
    }];
    let recipe = include_str!("../examples/inventory/recipe-v1.json");
    config.routing.extraction = serde_json::from_value(json!({
        "enabled": true,
        "routes": {
            (GROUP): {"project_ids": ["inventory"], "recipe": {
                "json": recipe, "sha256": format!("{:x}", Sha256::digest(recipe.as_bytes()))
            }}
        }
    }))
    .unwrap();
    let mut initial = config.clone();
    initial.server.ui_session_auth = true;
    initial.routing.extraction = Default::default();
    std::fs::write(&config_path, toml::to_string(&initial).unwrap()).unwrap();
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()
        .unwrap();
    let start = || {
        tokio::process::Command::new(env!("CARGO_BIN_EXE_tokenscavenger"))
            .arg("--config")
            .arg(&config_path)
            .current_dir(&dir.0)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap()
    };
    async fn ready_server(client: &reqwest::Client, base: &str, child: &mut tokio::process::Child) {
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                assert!(
                    child.try_wait().unwrap().is_none(),
                    "server exited during startup"
                );
                if client
                    .get(format!("{base}/readyz"))
                    .send()
                    .await
                    .is_ok_and(|r| r.status().is_success())
                {
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .expect("server readiness timeout");
    }

    let mut server = start();
    ready_server(&client, &base, &mut server).await;
    if std::env::var_os("TS_BROWSER_TEST").is_some() {
        let key = project(&client, &base, "browser", "stock-live", 40).await;
        let result = tokio::process::Command::new("node")
            .arg("tests/extraction_browser.cjs")
            .env("TEST_BASE", &base)
            .env("TEST_UPSTREAM", &upstream)
            .env("TEST_ADMIN", ADMIN)
            .env("TEST_KEY", key)
            .kill_on_drop(true)
            .status()
            .await
            .unwrap();
        assert!(result.success());
        server.kill().await.unwrap();
        mock_server.abort();
        return;
    }
    let flight_prompt = "Return flight and seat as JSON strings.";
    for (project_id, group, prompt) in [
        ("inventory", GROUP, EXTRACT_INSTRUCTION),
        ("flights", "flights", flight_prompt),
    ] {
        let output = tokio::process::Command::new(env!("CARGO_BIN_EXE_tokenscavenger"))
            .args([
                "extraction",
                "compile",
                "--group",
                group,
                "--project",
                project_id,
                "--instruction",
                prompt,
                "--examples",
                &format!("examples/{project_id}/training.json"),
                "--holdout",
                &format!("examples/{project_id}/holdout.json"),
            ])
            .output()
            .await
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let approval: Value = serde_json::from_slice(&output.stdout).unwrap();
        for expected in [200, 400] {
            let response = client
                .put(format!("{base}/admin/config"))
                .bearer_auth(ADMIN)
                .json(&approval)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
        }
    }
    let measure = std::env::var_os("TOKENSCAVENGER_BENCH_EXTRACTION_HTTP").is_some();
    let key = project(
        &client,
        &base,
        "inventory",
        GROUP,
        if measure { 10_000 } else { 8 },
    )
    .await;
    let send = |id: &str, alert: &str| {
        client
            .post(format!("{base}/v1/chat/completions"))
            .bearer_auth(&key)
            .header("x-request-id", id)
            .json(&request(alert))
            .send()
    };

    let mut invalid = serde_json::to_value(&config.routing.extraction).unwrap();
    invalid["routes"][GROUP]["recipe"]["sha256"] = json!("incorrect");
    let rejected = client
        .put(format!("{base}/admin/config"))
        .bearer_auth(ADMIN)
        .json(&json!({"routing": {"extraction": invalid}}))
        .send()
        .await
        .unwrap();
    assert_eq!(rejected.status(), 400);

    let hit: Value = send("binary-hit", ALERT)
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(hit["usage"]["total_tokens"], 0);
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let trace: Value = client
        .get(format!("{base}/admin/request-traces/binary-hit"))
        .bearer_auth(ADMIN)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let trace_text = trace.to_string();
    assert!(trace_text.contains("extraction_decision"));
    assert_eq!(trace["events"][0]["outcome"], "hit");
    assert!(!trace_text.contains("Café") && !trace_text.contains("4287"));

    let fallback: Value = send("binary-drift", &ALERT.replace("Alert v1", "Alert v2"))
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(fallback["usage"]["total_tokens"], 12);
    assert_eq!(calls.load(Ordering::Relaxed), 1);

    let flight_key = project(&client, &base, "flights", "flights", 4).await;
    for (prompt, input, expected_calls) in [
        (flight_prompt, "Boarding pass\nFlight: ZX991\nSeat: 11C", 1),
        (flight_prompt, "Boarding pass\nFlight: ZX991", 2),
        (
            "Different prompt",
            "Boarding pass\nFlight: ZX991\nSeat: 11C",
            3,
        ),
    ] {
        let mut body = request(input);
        body["model"] = json!("flights");
        body["messages"][0]["content"] = json!(prompt);
        let reply: Value = client
            .post(format!("{base}/v1/chat/completions"))
            .bearer_auth(&flight_key)
            .json(&body)
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(calls.load(Ordering::Relaxed), expected_calls);
        if expected_calls == 1 {
            assert_eq!(reply["usage"]["total_tokens"], 0);
            assert_eq!(
                serde_json::from_str::<Value>(
                    reply["choices"][0]["message"]["content"].as_str().unwrap()
                )
                .unwrap(),
                json!({"flight":"ZX991","seat":"11C"})
            );
        } else {
            assert_eq!(reply["usage"]["total_tokens"], 12);
        }
    }
    if measure {
        let largest = format!("{ALERT}{}", "x".repeat(32 * 1024 - ALERT.len()));
        let changed = ALERT.replace("Alert v1", "Alert v2");
        for (label, alert, providers) in [
            ("hit", ALERT, 0),
            ("miss", changed.as_str(), 1),
            ("max_size_miss", largest.as_str(), 1),
        ] {
            measure_http(
                &client,
                &base,
                &key,
                &calls,
                label,
                alert,
                providers,
                server.id(),
            )
            .await;
        }
    }
    for (group, header, field) in [
        ("stock-live", "Warehouse", "Item"),
        ("travel-live", "Boarding pass", "Seat"),
    ] {
        let token = project(&client, &base, group, group, 40).await;
        let outsider = project(&client, &base, &format!("{group}-other"), group, 4).await;
        let learn = |action: &str| {
            client
                .post(format!("{base}/admin/extraction/learning"))
                .bearer_auth(ADMIN)
                .json(&if action == "start" {
                    json!({"action":action,"project":group,"group":group})
                } else {
                    json!({"action":action,"group":group})
                })
                .send()
        };
        let chat = |key: &str, value: &str| {
            let mut body = request(&format!("{header}\n{field}: {value}"));
            body["model"] = json!(group);
            body["messages"][0]["content"] = json!(format!("Extract {field} as JSON"));
            client
                .post(format!("{base}/v1/chat/completions"))
                .bearer_auth(key)
                .json(&body)
                .send()
        };
        let status = || async {
            learn("status")
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .json::<Value>()
                .await
                .unwrap()
        };
        let approve = |payload: &Value| {
            client
                .put(format!("{base}/admin/config"))
                .bearer_auth(ADMIN)
                .json(payload)
                .send()
        };
        let denied = client
            .post(format!("{base}/admin/extraction/learning"))
            .bearer_auth(ADMIN)
            .json(&json!({"action":"start","project":"inventory","group":group}))
            .send()
            .await
            .unwrap();
        assert_eq!(denied.status(), 400);
        assert_eq!(status().await["status"], "inactive");
        assert!(
            client
                .post(format!("{base}/admin/extraction/learning"))
                .bearer_auth(&token)
                .json(&json!({"action":"status","group":group}))
                .send()
                .await
                .unwrap()
                .status()
                .is_client_error()
        );
        for round in 0..3 {
            learn("start").await.unwrap().error_for_status().unwrap();
            chat(&outsider, "foreign")
                .await
                .unwrap()
                .error_for_status()
                .unwrap();
            assert_eq!(status().await["distinct_inputs"], 0);
            let before = calls.load(Ordering::Relaxed);
            for value in [
                "red", "red", "green", "blue", "orange", "purple", "yellow", "black",
            ] {
                let reply = chat(&token, value)
                    .await
                    .unwrap()
                    .error_for_status()
                    .unwrap()
                    .json::<Value>()
                    .await
                    .unwrap();
                assert_eq!(reply["usage"]["total_tokens"], 12);
            }
            assert_eq!(calls.load(Ordering::Relaxed), before + 8);
            let pending = status().await;
            assert_eq!(pending["verified"], 4, "{pending}");
            assert!(pending.get("approval").is_none());
            if round == 0 {
                chat(&token, "disagree")
                    .await
                    .unwrap()
                    .error_for_status()
                    .unwrap();
                assert_eq!(status().await["status"], "rejected");
                learn("cancel").await.unwrap().error_for_status().unwrap();
                continue;
            }
            chat(&token, "brown")
                .await
                .unwrap()
                .error_for_status()
                .unwrap();
            let ready = status().await;
            assert_eq!(ready["status"], "ready");
            assert!(!ready.to_string().contains("orange"));
            let payload = &ready["approval"];
            if round == 1 {
                learn("cancel").await.unwrap().error_for_status().unwrap();
                assert_eq!(approve(payload).await.unwrap().status(), 400);
                continue;
            }
            let config_response = client
                .get(format!("{base}/admin/config"))
                .bearer_auth(ADMIN)
                .send()
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .json::<Value>()
                .await
                .unwrap();
            assert_eq!(config_response["server"]["master_api_key"], "********");
            approve(&json!({"routing":{"extraction":config_response["routing"]["extraction"],"agent":config_response["routing"]["agent"]},
                "server":{"master_api_key":config_response["server"]["master_api_key"]}})).await.unwrap().error_for_status().unwrap();
            assert_eq!(status().await["session"], ready["session"]);
            let before = calls.load(Ordering::Relaxed);
            chat(&token, "disagree")
                .await
                .unwrap()
                .error_for_status()
                .unwrap();
            assert_eq!(calls.load(Ordering::Relaxed), before + 1);
            assert_eq!(status().await["status"], "ready");
            approve(payload).await.unwrap().error_for_status().unwrap();
            assert_eq!(approve(payload).await.unwrap().status(), 400);
            assert_eq!(status().await["status"], "inactive");
            server.kill().await.unwrap();
            server = start();
            ready_server(&client, &base, &mut server).await;
            let local = chat(&token, "silver")
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .json::<Value>()
                .await
                .unwrap();
            assert_eq!(local["usage"]["total_tokens"], 0);
            assert_eq!(
                serde_json::from_str::<Value>(
                    local["choices"][0]["message"]["content"].as_str().unwrap()
                )
                .unwrap(),
                json!({(field.to_lowercase()):"silver"})
            );
            assert_eq!(calls.load(Ordering::Relaxed), before + 1);
            chat(&outsider, "silver")
                .await
                .unwrap()
                .error_for_status()
                .unwrap();
            assert_eq!(calls.load(Ordering::Relaxed), before + 2);
        }
    }
    let calls_before_race = calls.load(Ordering::Relaxed);
    let race = project(&client, &base, "race-wal", GROUP, 1).await;
    let mut revised = serde_json::to_value(&config.routing.extraction).unwrap();
    revised["routes"][GROUP]["project_ids"] = json!(["inventory", "race-wal"]);
    client
        .put(format!("{base}/admin/config"))
        .bearer_auth(ADMIN)
        .json(&json!({"routing":{"extraction":revised}}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let outcomes = futures::future::join_all((0..8).map(|index| {
        client
            .post(format!("{base}/v1/chat/completions"))
            .bearer_auth(&race)
            .header("x-request-id", format!("wal-race-{index}"))
            .json(&request(ALERT))
            .send()
    }))
    .await;
    let statuses: Vec<_> = outcomes
        .into_iter()
        .map(|r| r.unwrap().status().as_u16())
        .collect();
    assert_eq!(statuses.iter().filter(|&&status| status == 200).count(), 1);
    assert_eq!(statuses.iter().filter(|&&status| status == 429).count(), 7);
    assert_eq!(calls.load(Ordering::Relaxed), calls_before_race);

    config.routing.extraction.enabled = false;
    client
        .put(format!("{base}/admin/config"))
        .bearer_auth(ADMIN)
        .json(&json!({"routing": {"extraction": &config.routing.extraction}}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let disabled: Value = send("binary-hot-disabled", ALERT)
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(disabled["usage"]["total_tokens"], 12);
    assert_eq!(calls.load(Ordering::Relaxed), calls_before_race + 1);
    server.kill().await.unwrap();
    let mut server = start();
    ready_server(&client, &base, &mut server).await;
    let fallback: Value = send("binary-disabled", ALERT)
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(fallback["usage"]["total_tokens"], 12);
    assert_eq!(calls.load(Ordering::Relaxed), calls_before_race + 2);
    if measure {
        measure_http(
            &client,
            &base,
            &key,
            &calls,
            "disabled",
            ALERT,
            1,
            server.id(),
        )
        .await;
    }
    server.kill().await.unwrap();
    mock_server.abort();
}

#[allow(clippy::too_many_arguments)]
async fn measure_http(
    client: &reqwest::Client,
    base: &str,
    key: &str,
    calls: &std::sync::atomic::AtomicU32,
    label: &str,
    alert: &str,
    expected_upstream: u32,
    server_pid: Option<u32>,
) {
    use std::time::Instant;
    const CONCURRENT: usize = 8;
    const WARMUP: usize = 2;
    const BATCHES: usize = 16;
    let before = calls.load(Ordering::Relaxed);
    let mut timings = Vec::with_capacity(CONCURRENT * BATCHES);
    let mut measured_start = Instant::now();
    for batch in 0..WARMUP + BATCHES {
        if batch == WARMUP {
            measured_start = Instant::now();
        }
        let results = futures::future::join_all((0..CONCURRENT).map(|_| async {
            let started = Instant::now();
            let response = client
                .post(format!("{base}/v1/chat/completions"))
                .bearer_auth(key)
                .json(&request(alert))
                .send()
                .await
                .unwrap()
                .error_for_status()
                .unwrap()
                .bytes()
                .await
                .unwrap();
            assert!(!response.is_empty());
            started.elapsed()
        }))
        .await;
        if batch >= WARMUP {
            timings.extend(results);
        }
    }
    let throughput = timings.len() as f64 / measured_start.elapsed().as_secs_f64();
    let actual = calls.load(Ordering::Relaxed) - before;
    assert_eq!(
        actual,
        (CONCURRENT * (WARMUP + BATCHES)) as u32 * expected_upstream
    );
    let rss_kib = server_pid.and_then(|pid| {
        let result = std::process::Command::new("ps")
            .args(["-o", "rss=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        let text = std::str::from_utf8(&result.stdout).ok()?;
        text.trim().parse::<u64>().ok()
    });
    println!("{label}: post-batch server RSS KiB={rss_kib:?}");
    timings.sort_unstable();
    let quantile = |percent: usize| {
        timings[(timings.len() * percent / 100).min(timings.len() - 1)].as_secs_f64() * 1000.0
    };
    println!(
        "{label}: n={}, p50={:.2}ms p95={:.2}ms p99={:.2}ms {:.1} req/s upstream={actual} (includes warmup)",
        timings.len(),
        quantile(50),
        quantile(95),
        quantile(99),
        throughput
    );
}
