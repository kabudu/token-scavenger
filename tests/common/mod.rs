//! Shared test utilities — mock provider HTTP server.
//!
//! Provides a configurable mock server that simulates provider API responses
//! for integration and E2E testing.

use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Sse},
    routing::{get, post},
};
use std::sync::{Arc, Mutex};

/// Configurable mock provider state.
#[derive(Clone, Default)]
pub struct MockProviderState {
    pub extract_labels: bool,
    pub delay_ms: u64,
    pub status_code: u16,
    pub embeddings_status_code: u16,
    pub embeddings_error_body: Option<String>,
    pub model_ids: Vec<String>,
    pub fail_count: Arc<Mutex<u32>>,
    pub succeed_after: u32,
    pub usage_tokens: (u32, u32),
    pub chat_requests: Arc<std::sync::atomic::AtomicU32>,
    /// When set, the mock waits for notification after the first SSE chunk.
    pub hold_stream_after_first_chunk: Option<Arc<tokio::sync::Notify>>,
}

/// Start a mock provider server on a random port. Returns (base_url, join_handle).
pub async fn start_mock_server(state: MockProviderState) -> (String, tokio::task::JoinHandle<()>) {
    let state = Arc::new(state);

    let app = Router::new()
        .route("/v1/chat/completions", post(chat_handler))
        .route("/v1/embeddings", post(embeddings_handler))
        .route("/v1/models", get(models_handler))
        .route("/healthz", get(|| async { "ok" }))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let addr_str = format!("http://{}", addr);

    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    (addr_str, handle)
}

async fn chat_handler(
    State(state): State<Arc<MockProviderState>>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let stream = body
        .get("stream")
        .and_then(|s| s.as_bool())
        .unwrap_or(false);

    state
        .chat_requests
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    tokio::time::sleep(std::time::Duration::from_millis(state.delay_ms)).await;

    // Check fail-after count
    let mut fails = state.fail_count.lock().unwrap();
    if *fails < state.succeed_after {
        *fails += 1;
        let status =
            StatusCode::from_u16(state.status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        return (
            status,
            Json(serde_json::json!({"error": {"message": "mock failure"}})),
        )
            .into_response();
    }

    let classifier = body
        .get("messages")
        .and_then(|messages| messages.as_array())
        .is_some_and(|messages| {
            messages.iter().any(|message| {
                message["content"]
                    .as_str()
                    .is_some_and(|text| text.contains("Classify the task into one tier"))
            })
        });
    if classifier {
        return (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": "chatcmpl-classifier",
                "object": "chat.completion",
                "created": 1,
                "model": body.get("model").and_then(|model| model.as_str()).unwrap_or("classifier"),
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "{\"tier\":\"economy\",\"confidence\":0.95}"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 8, "completion_tokens": 8, "total_tokens": 16}
            })),
        )
            .into_response();
    }

    if stream {
        // Return SSE stream
        let hold = state.hold_stream_after_first_chunk.clone();
        let stream = async_stream::stream! {
            yield Ok::<_, std::convert::Infallible>(
                axum::response::sse::Event::default().data(
                    r#"{"id":"chatcmpl-1","object":"chat.completion.chunk","created":1,"model":"test","choices":[{"index":0,"delta":{"content":"Mock"},"finish_reason":null}]}"#,
                )
            );
            if let Some(hold) = hold {
                hold.notified().await;
            }
            yield Ok(
                axum::response::sse::Event::default().data(
                    r#"{"id":"chatcmpl-1","object":"chat.completion.chunk","created":1,"model":"test","choices":[{"index":0,"delta":{"content":" stream"},"finish_reason":null}]}"#,
                )
            );
            yield Ok(axum::response::sse::Event::default().data("[DONE]"));
        };
        Sse::new(stream).into_response()
    } else {
        let content = if state.extract_labels {
            let input = body["messages"][1]["content"].as_str().unwrap_or_default();
            let mut fields = serde_json::Map::new();
            for line in input.lines().skip(1) {
                if let Some((key, value)) = line.split_once(": ") {
                    fields.insert(
                        key.to_lowercase(),
                        serde_json::json!(if value == "disagree" { "other" } else { value }),
                    );
                }
            }
            serde_json::Value::Object(fields).to_string()
        } else {
            "Mock response".to_owned()
        };
        (
            StatusCode::OK,
            Json(serde_json::json!({
                "id": "chatcmpl-1",
                "object": "chat.completion",
                "created": 1,
                "model": "test-model",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": content},
                    "finish_reason": "stop"
                }],
                "usage": {
                    "prompt_tokens": state.usage_tokens.0,
                    "completion_tokens": state.usage_tokens.1,
                    "total_tokens": state.usage_tokens.0 + state.usage_tokens.1
                }
            })),
        )
            .into_response()
    }
}

async fn models_handler(State(state): State<Arc<MockProviderState>>) -> impl IntoResponse {
    let model_ids = if state.model_ids.is_empty() {
        vec!["test-model".to_string()]
    } else {
        state.model_ids.clone()
    };
    let data = model_ids
        .into_iter()
        .map(|id| serde_json::json!({"id": id, "object": "model", "created": 0, "owned_by": "test-org"}))
        .collect::<Vec<_>>();
    Json(serde_json::json!({
        "object": "list",
        "data": data
    }))
}

async fn embeddings_handler(
    State(state): State<Arc<MockProviderState>>,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    tokio::time::sleep(std::time::Duration::from_millis(state.delay_ms)).await;

    let status_code = if state.embeddings_status_code == 0 {
        StatusCode::OK
    } else {
        StatusCode::from_u16(state.embeddings_status_code)
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
    };
    if !status_code.is_success() {
        let message = state
            .embeddings_error_body
            .clone()
            .unwrap_or_else(|| "mock embeddings failure".into());
        return (
            status_code,
            Json(serde_json::json!({"error": {"message": message}})),
        )
            .into_response();
    }

    let model = body
        .get("model")
        .and_then(|value| value.as_str())
        .unwrap_or("test-embedding-model");

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "object": "list",
            "model": model,
            "data": [{
                "object": "embedding",
                "index": 0,
                "embedding": [0.125, -0.25, 0.5]
            }],
            "usage": {
                "prompt_tokens": state.usage_tokens.0,
                "total_tokens": state.usage_tokens.0
            }
        })),
    )
        .into_response()
}
