use crate::api::openai::chat::{
    ChatMessage, NormalizedChatRequest, ProviderChatResponse, ProviderUsage, ResponseFormat,
    ToolCall, ToolDefinition,
};
use crate::api::openai::embeddings::{
    EmbeddingData, NormalizedEmbeddingsRequest, ProviderEmbeddingsResponse,
};
use crate::config::schema::ProviderConfig;
use crate::discovery::curated::DiscoveredModel;
use crate::providers::http::{ProviderHttp, bearer_auth_from_key};
use crate::providers::normalization::parse_rate_limit_headers;
use crate::providers::traits::*;
use serde::{Deserialize, Serialize};
use url::Url;

/// Ensure a URL has a trailing slash so that `Url::join` appends relative paths
/// as sub-paths rather than replacing the last path segment.
/// E.g. `https://api.groq.com/openai/v1` → `https://api.groq.com/openai/v1/`
pub fn with_trailing_slash(url: &Url) -> Url {
    let s = url.as_str();
    if s.ends_with('/') {
        url.clone()
    } else {
        Url::parse(&format!("{}/", s)).expect("Appending / to valid URL should be valid")
    }
}

#[derive(Serialize)]
struct BorrowedChatMessage<'a> {
    role: &'a str,
    content: Option<&'a serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<&'a [ToolCall]>,
}

#[derive(Serialize)]
struct StreamOptions {
    include_usage: bool,
}

#[derive(Serialize)]
struct OpenAiChatBody<'a> {
    model: &'a str,
    messages: Vec<BorrowedChatMessage<'a>>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream_options: Option<StreamOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_completion_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stop: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    presence_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    frequency_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<&'a ResponseFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<&'a [ToolDefinition]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_choice: Option<&'a serde_json::Value>,
}

fn borrow_chat_messages(messages: &[ChatMessage]) -> Vec<BorrowedChatMessage<'_>> {
    messages
        .iter()
        .map(|message| BorrowedChatMessage {
            role: &message.role,
            content: message.content.as_ref(),
            name: message.name.as_deref(),
            tool_call_id: message.tool_call_id.as_deref(),
            tool_calls: message.tool_calls.as_deref(),
        })
        .collect()
}

/// Request customization flags for OpenAI-compatible chat endpoints.
#[derive(Debug, Clone, Copy, Default)]
pub struct OpenAiChatOptions {
    /// Send `max_completion_tokens` instead of legacy `max_tokens`.
    /// Required by OpenAI reasoning / GPT-5+ models and accepted across modern OpenAI chat models.
    pub use_max_completion_tokens: bool,
    /// Omit sampling parameters (`temperature`, `top_p`, `presence_penalty`, `frequency_penalty`)
    /// that OpenAI reasoning / GPT-5+ models reject when non-default.
    pub omit_sampling_params: bool,
}

fn openai_chat_body(
    request: &NormalizedChatRequest,
    stream: bool,
    options: OpenAiChatOptions,
) -> OpenAiChatBody<'_> {
    let (max_tokens, max_completion_tokens) = match request.max_tokens {
        Some(value) if options.use_max_completion_tokens => (None, Some(value)),
        Some(value) => (Some(value), None),
        None => (None, None),
    };
    OpenAiChatBody {
        model: &request.model,
        messages: borrow_chat_messages(&request.messages),
        stream,
        stream_options: stream.then_some(StreamOptions {
            include_usage: true,
        }),
        temperature: (!options.omit_sampling_params)
            .then_some(request.temperature)
            .flatten(),
        top_p: (!options.omit_sampling_params)
            .then_some(request.top_p)
            .flatten(),
        max_tokens,
        max_completion_tokens,
        stop: request.stop.as_deref(),
        presence_penalty: (!options.omit_sampling_params)
            .then_some(request.presence_penalty)
            .flatten(),
        frequency_penalty: (!options.omit_sampling_params)
            .then_some(request.frequency_penalty)
            .flatten(),
        user: request.user.as_deref(),
        response_format: request.response_format.as_ref(),
        tools: request.tools.as_deref(),
        tool_choice: request.tool_choice.as_ref(),
    }
}

fn should_retry_with_min_max_tokens(request: &NormalizedChatRequest, body: &str) -> bool {
    let body_lower = body.to_ascii_lowercase();
    request.max_tokens.is_none()
        && body_lower.contains("max_tokens")
        && !body_lower.contains("got -")
        && !body_lower.contains("value=-")
        && (body_lower.contains("at least 1")
            || body_lower.contains("greater than or equal to 1")
            || body_lower.contains("minimum")
            || body_lower.contains("got 0")
            || body_lower.contains("value=0"))
}

fn with_min_max_tokens(mut request: NormalizedChatRequest) -> NormalizedChatRequest {
    request.max_tokens = Some(1);
    request
}

pub fn provider_base_url(
    provider_id: &str,
    config: &ProviderConfig,
    default_base_url: &str,
) -> Url {
    if let Some(u) = config.base_url.as_deref() {
        match Url::parse(u) {
            Ok(parsed) => parsed,
            Err(err) => {
                tracing::warn!(
                    provider = %provider_id,
                    base_url = %u,
                    error = %err,
                    "Invalid provider base_url; falling back to default"
                );
                default_base_url
                    .parse()
                    .expect("default provider base_url must be valid")
            }
        }
    } else {
        default_base_url
            .parse()
            .expect("default provider base_url must be valid")
    }
}

/// Helper to execute an OpenAI-compatible chat completions request.
/// Used by providers like Groq, Cerebras, Mistral, OpenRouter, NVIDIA, etc.
pub async fn openai_chat_completions(
    ctx: &ProviderContext,
    request: NormalizedChatRequest,
    provider_id: &str,
) -> Result<ProviderChatResponse, ProviderError> {
    openai_chat_completions_with_options(ctx, request, provider_id, OpenAiChatOptions::default())
        .await
}

/// Helper to execute an OpenAI-compatible chat completions request with custom options.
pub async fn openai_chat_completions_with_options(
    ctx: &ProviderContext,
    request: NormalizedChatRequest,
    provider_id: &str,
    options: OpenAiChatOptions,
) -> Result<ProviderChatResponse, ProviderError> {
    let url = with_trailing_slash(&ctx.base_url)
        .join("chat/completions")
        .map_err(|e| ProviderError::Other(e.to_string()))?;

    let headers = bearer_auth_from_key(ctx.api_key.as_deref());
    let start = std::time::Instant::now();
    let body = openai_chat_body(&request, false, options);
    let mut resp =
        ProviderHttp::post_json(&ctx.client, url.clone(), headers.clone(), &body).await?;
    let latency_ms = start.elapsed().as_millis() as i64;

    let mut rate_limits = parse_rate_limit_headers(resp.headers());
    let mut status = resp.status();
    let mut response_body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

    if !status.is_success() {
        let msg = response_body
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("unknown error");
        if should_retry_with_min_max_tokens(&request, msg) {
            tracing::info!(
                provider = %provider_id,
                model = %request.model,
                "Retrying OpenAI-compatible request with max_tokens=1 after upstream rejected omitted token limit"
            );
            let retry_request = with_min_max_tokens(request.clone());
            let retry_body = openai_chat_body(&retry_request, false, options);
            resp = ProviderHttp::post_json(&ctx.client, url, headers, &retry_body).await?;
            rate_limits = parse_rate_limit_headers(resp.headers());
            status = resp.status();
            response_body = resp
                .json()
                .await
                .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;
        }
    }

    if !status.is_success() {
        let msg = response_body
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("unknown error");
        return Err(classify_error_with_rate_limits(
            status.as_u16(),
            msg,
            &rate_limits,
        ));
    }

    let model = response_body
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or(&request.model)
        .to_string();

    let choices = response_body
        .get("choices")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|c| {
                    let message = c.get("message")?;
                    let content = message
                        .get("content")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    let role = message
                        .get("role")
                        .and_then(|v| v.as_str())
                        .unwrap_or("assistant")
                        .to_string();
                    let finish_reason = c
                        .get("finish_reason")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    let tool_calls =
                        message
                            .get("tool_calls")
                            .and_then(|v| v.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|tc| {
                                        let id = tc.get("id")?.as_str()?.to_string();
                                        let func = tc.get("function")?;
                                        let name = func.get("name")?.as_str()?.to_string();
                                        let args = func.get("arguments")?.as_str()?.to_string();
                                        Some(ToolCall {
                                            id,
                                            call_type: "function".to_string(),
                                            function: crate::api::openai::chat::ToolCallFunction {
                                                name,
                                                arguments: args,
                                            },
                                        })
                                    })
                                    .collect()
                            });
                    Some((content, role, finish_reason, tool_calls))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let first = choices.into_iter().next();
    let (content, _role, finish_reason, tool_calls) =
        first.unwrap_or((None, "assistant".into(), None, None));

    let usage = response_body.get("usage").map(parse_openai_usage);

    Ok(ProviderChatResponse {
        provider_id: provider_id.to_string(),
        model_id: model,
        content,
        tool_calls,
        finish_reason,
        usage,
        latency_ms,
    })
}

/// Helper to discover models via OpenAI-compatible /v1/models endpoint.
pub async fn openai_discover_models(
    ctx: &ProviderContext,
    provider_id: &str,
) -> Result<Vec<DiscoveredModel>, ProviderError> {
    // Ensure the base URL has a trailing slash so joining "models" appends it
    // as a sub-path rather than replacing the last segment.
    let url = with_trailing_slash(&ctx.base_url)
        .join("models")
        .map_err(|e| ProviderError::Other(e.to_string()))?;

    let resp = ProviderHttp::get(
        &ctx.client,
        url,
        bearer_auth_from_key(ctx.api_key.as_deref()),
    )
    .await?;

    let status = resp.status();
    let body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

    if !status.is_success() {
        return Err(ProviderError::Other(format!("Discovery failed: {}", body)));
    }

    let models = body
        .get("data")
        .and_then(|d| d.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|m| {
                    let id = m.get("id")?.as_str()?.to_string();
                    Some(DiscoveredModel {
                        provider_id: provider_id.to_string(),
                        upstream_model_id: id.clone(),
                        display_name: Some(id.clone()),
                        endpoint_compatibility: vec!["chat".into()],
                        context_window: m
                            .get("max_context_length")
                            .and_then(|v| v.as_u64())
                            .or_else(|| m.get("context_length").and_then(|v| v.as_u64())),
                        free_tier: true,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    Ok(models)
}

/// Helper to execute an OpenAI-compatible embeddings request.
pub async fn openai_embeddings(
    ctx: &ProviderContext,
    request: NormalizedEmbeddingsRequest,
    provider_id: &str,
) -> Result<ProviderEmbeddingsResponse, ProviderError> {
    let url = with_trailing_slash(&ctx.base_url)
        .join("embeddings")
        .map_err(|e| ProviderError::Other(e.to_string()))?;

    #[derive(Serialize)]
    struct OpenAiEmbeddingsBody<'a> {
        model: &'a str,
        input: &'a [String],
        #[serde(skip_serializing_if = "Option::is_none")]
        encoding_format: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        user: Option<&'a str>,
    }

    let body = OpenAiEmbeddingsBody {
        model: &request.model,
        input: &request.input,
        encoding_format: request.encoding_format.as_deref(),
        user: request.user.as_deref(),
    };

    let start = std::time::Instant::now();
    let resp = ProviderHttp::post_json(
        &ctx.client,
        url,
        bearer_auth_from_key(ctx.api_key.as_deref()),
        &body,
    )
    .await?;
    let latency_ms = start.elapsed().as_millis() as i64;
    let status = resp.status();
    let rate_limits = parse_rate_limit_headers(resp.headers());

    if !status.is_success() {
        let body_text = resp.text().await.unwrap_or_default();
        let msg = extract_error_message(&body_text);
        return Err(classify_error_with_rate_limits(
            status.as_u16(),
            &msg,
            &rate_limits,
        ));
    }

    let response_body: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

    let model = response_body
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or(&request.model)
        .to_string();

    let data = response_body
        .get("data")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| {
                    let embedding = item
                        .get("embedding")?
                        .as_array()?
                        .iter()
                        .filter_map(|value| value.as_f64())
                        .collect::<Vec<_>>();
                    Some(EmbeddingData {
                        object: item
                            .get("object")
                            .and_then(|v| v.as_str())
                            .unwrap_or("embedding")
                            .to_string(),
                        index: item.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        embedding,
                    })
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    if data.is_empty() {
        return Err(ProviderError::MalformedResponse(
            "embeddings response contained no embedding vectors".into(),
        ));
    }

    let usage = response_body.get("usage").map_or(
        ProviderUsage {
            prompt_tokens: 0,
            completion_tokens: 0,
            total_tokens: 0,
            prompt_cache_hit_tokens: None,
            prompt_cache_miss_tokens: None,
            reasoning_tokens: None,
        },
        |usage| ProviderUsage {
            prompt_tokens: usage
                .get("prompt_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            completion_tokens: usage
                .get("completion_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            total_tokens: usage
                .get("total_tokens")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            prompt_cache_hit_tokens: None,
            prompt_cache_miss_tokens: None,
            reasoning_tokens: None,
        },
    );

    Ok(ProviderEmbeddingsResponse {
        provider_id: provider_id.to_string(),
        model_id: model,
        data,
        usage,
        latency_ms,
    })
}

pub async fn probe_openai_embeddings(
    ctx: &ProviderContext,
    model: &str,
    provider_id: &str,
) -> Result<(), ProviderError> {
    openai_embeddings(
        ctx,
        NormalizedEmbeddingsRequest {
            model: model.to_string(),
            input: vec!["tokenscavenger embedding capability probe".into()],
            encoding_format: None,
            user: None,
        },
        provider_id,
    )
    .await
    .map(|_| ())
}

/// Parse a single SSE data line and extract the JSON payload slice without allocating.
/// Returns `None` for non-data lines and `Some("")` for `[DONE]`.
fn parse_sse_line(line: &str) -> Option<&str> {
    let data = line.strip_prefix("data:")?;
    let trimmed = data.trim_start().trim_end();
    if trimmed == "[DONE]" {
        return Some("");
    }
    Some(trimmed)
}

#[derive(Deserialize)]
struct SseErrorBody {
    message: Option<String>,
    code: Option<serde_json::Value>,
    #[serde(rename = "type")]
    error_type: Option<String>,
}

#[derive(Deserialize)]
struct SseChunk {
    error: Option<SseErrorBody>,
    #[serde(default)]
    choices: Vec<SseChoice>,
    usage: Option<SseUsage>,
}

#[derive(Deserialize)]
struct SseChoice {
    delta: Option<SseDelta>,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct SseDelta {
    role: Option<String>,
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<SseToolCall>>,
}

#[derive(Deserialize)]
struct SseToolCall {
    #[serde(default)]
    index: u32,
    id: Option<String>,
    function: Option<SseToolFunction>,
}

#[derive(Deserialize)]
struct SseToolFunction {
    name: Option<String>,
    #[serde(default)]
    arguments: String,
}

#[derive(Deserialize)]
struct SseUsage {
    #[serde(default)]
    prompt_tokens: u32,
    #[serde(default)]
    completion_tokens: u32,
    #[serde(default)]
    total_tokens: u32,
}

fn classify_sse_error_body(error: &SseErrorBody) -> ProviderError {
    let message = error
        .message
        .as_deref()
        .unwrap_or("upstream streaming error");
    let code = error
        .code
        .as_ref()
        .and_then(|value| {
            value
                .as_u64()
                .map(|v| v.to_string())
                .or_else(|| value.as_str().map(str::to_string))
        })
        .unwrap_or_default();
    let error_type = error.error_type.as_deref().unwrap_or_default();
    let classification = format!("{code} {error_type} {message}").to_ascii_lowercase();
    let status = if code == "429"
        || classification.contains("rate_limit")
        || classification.contains("rate limit")
    {
        429
    } else {
        500
    };
    classify_error(status, message)
}

#[cfg(test)]
fn classify_sse_error(data: &serde_json::Value) -> Option<ProviderError> {
    let chunk: SseChunk = serde_json::from_value(data.clone()).ok()?;
    chunk.error.as_ref().map(classify_sse_error_body)
}

/// Stream OpenAI-compatible SSE chat completions through a channel.
/// Makes a POST to /chat/completions with stream: true, then parses SSE events
/// and sends them through the provided sender.
pub async fn openai_stream_completions(
    ctx: &ProviderContext,
    request: NormalizedChatRequest,
    provider_id: &str,
    tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
) -> Result<(), ProviderError> {
    openai_stream_completions_with_options(
        ctx,
        request,
        provider_id,
        tx,
        OpenAiChatOptions::default(),
    )
    .await
}

/// Stream OpenAI-compatible SSE chat completions with custom request options.
pub async fn openai_stream_completions_with_options(
    ctx: &ProviderContext,
    request: NormalizedChatRequest,
    provider_id: &str,
    tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
    options: OpenAiChatOptions,
) -> Result<(), ProviderError> {
    let url = with_trailing_slash(&ctx.base_url)
        .join("chat/completions")
        .map_err(|e| ProviderError::Other(e.to_string()))?;

    let headers = bearer_auth_from_key(ctx.api_key.as_deref());
    let body = openai_chat_body(&request, true, options);

    let mut resp = ctx
        .client
        .post(url.clone())
        .headers(headers.clone())
        .json(&body)
        .timeout(ctx.request_timeout)
        .send()
        .await
        .map_err(|e| {
            if e.is_timeout() {
                ProviderError::Timeout
            } else {
                ProviderError::Http(e.to_string())
            }
        })?;

    let status = resp.status();
    if !status.is_success() {
        let body_text = resp.text().await.unwrap_or_default();
        if should_retry_with_min_max_tokens(&request, &body_text) {
            tracing::info!(
                provider = %provider_id,
                model = %request.model,
                "Retrying OpenAI-compatible stream with max_tokens=1 after upstream rejected omitted token limit"
            );
            let retry_request = with_min_max_tokens(request.clone());
            let retry_body = openai_chat_body(&retry_request, true, options);
            resp = ctx
                .client
                .post(url)
                .headers(headers)
                .json(&retry_body)
                .timeout(ctx.request_timeout)
                .send()
                .await
                .map_err(|e| {
                    if e.is_timeout() {
                        ProviderError::Timeout
                    } else {
                        ProviderError::Http(e.to_string())
                    }
                })?;
            let retry_status = resp.status();
            if !retry_status.is_success() {
                let retry_body_text = resp.text().await.unwrap_or_default();
                return Err(classify_error(retry_status.as_u16(), &retry_body_text));
            }
        } else {
            return Err(classify_error(status.as_u16(), &body_text));
        }
    }

    if !resp.status().is_success() {
        let status = resp.status();
        let body_text = resp.text().await.unwrap_or_default();
        return Err(classify_error(status.as_u16(), &body_text));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let created = chrono::Utc::now().timestamp();
    let model = request.model.clone();

    // Read SSE stream line by line via BytesMut (O(N) framing + UTF-8 safe across TCP chunks)
    let mut stream = resp.bytes_stream();
    let mut buffer = bytes::BytesMut::with_capacity(4096);

    use futures::StreamExt;
    while let Some(chunk_result) = stream.next().await {
        match chunk_result {
            Ok(chunk) => {
                buffer.extend_from_slice(&chunk);

                // Process complete lines
                while let Some(newline_pos) = buffer.iter().position(|&b| b == b'\n') {
                    let raw_line = buffer.split_to(newline_pos + 1);
                    let line = match std::str::from_utf8(&raw_line) {
                        Ok(s) => s.trim(),
                        Err(_) => continue,
                    };

                    if line.is_empty() {
                        // Empty line = end of SSE event
                        continue;
                    }

                    if let Some(json_str) = parse_sse_line(line) {
                        if json_str.is_empty() {
                            // [DONE] sentinel
                            let _ = tx.send(crate::api::openai::stream::StreamEvent::Done).await;
                            return Ok(());
                        }

                        // Parse the SSE data into typed structs (no untyped serde_json::Value tree)
                        match serde_json::from_str::<SseChunk>(json_str) {
                            Ok(data) => {
                                if let Some(error) = data.error.as_ref() {
                                    return Err(classify_sse_error_body(error));
                                }
                                for choice in data.choices {
                                    let finish = choice.finish_reason;
                                    let (role, content, tool_calls) = match choice.delta {
                                        Some(d) => (d.role, d.content, d.tool_calls),
                                        None => (None, None, None),
                                    };

                                    if content.is_some() || finish.is_some() {
                                        let _ = tx
                                            .send(crate::api::openai::stream::StreamEvent::Chunk {
                                                id: id.clone(),
                                                created,
                                                model: model.clone(),
                                                delta: crate::api::openai::chat::StreamDelta {
                                                    role,
                                                    content,
                                                },
                                                finish_reason: finish,
                                            })
                                            .await;
                                    }

                                    if let Some(tool_calls) = tool_calls {
                                        for tool_call in tool_calls {
                                            let (function_name, function_arguments) =
                                                match tool_call.function {
                                                    Some(f) => (f.name, f.arguments),
                                                    None => (None, String::new()),
                                                };
                                            if tool_call.id.is_some()
                                                || function_name.is_some()
                                                || !function_arguments.is_empty()
                                            {
                                                let _ = tx
                                                    .send(
                                                        crate::api::openai::stream::StreamEvent::ToolCallChunk {
                                                            id: id.clone(),
                                                            created,
                                                            model: model.clone(),
                                                            index: tool_call.index,
                                                            tool_call_id: tool_call.id,
                                                            function_name,
                                                            function_arguments,
                                                        },
                                                    )
                                                    .await;
                                            }
                                        }
                                    }
                                }

                                // Check for usage metadata (OpenAI sends `"usage": null` on intermediate SSE chunks)
                                if let Some(usage) = data.usage {
                                    let _ = tx
                                        .send(crate::api::openai::stream::StreamEvent::Usage {
                                            id: id.clone(),
                                            created,
                                            model: model.clone(),
                                            prompt_tokens: usage.prompt_tokens,
                                            completion_tokens: usage.completion_tokens,
                                            total_tokens: usage.total_tokens,
                                        })
                                        .await;
                                }
                            }
                            Err(error) => {
                                tracing::warn!(
                                    provider = %provider_id,
                                    %error,
                                    "Ignoring malformed upstream SSE data frame"
                                );
                            }
                        }
                    }
                }
            }
            Err(e) => {
                return Err(ProviderError::Http(format!("Stream error: {}", e)));
            }
        }
    }

    // Stream ended without [DONE]
    let _ = tx.send(crate::api::openai::stream::StreamEvent::Done).await;
    Ok(())
}

/// Classify HTTP status codes into provider errors.
pub fn classify_error(status: u16, message: &str) -> ProviderError {
    classify_error_with_rate_limits(status, message, &Default::default())
}

fn extract_error_message(body_text: &str) -> String {
    if body_text.trim().is_empty() {
        return "unknown error".into();
    }
    serde_json::from_str::<serde_json::Value>(body_text)
        .ok()
        .and_then(|body| {
            body.get("error")
                .and_then(|error| error.get("message"))
                .and_then(|message| message.as_str())
                .or_else(|| body.get("message").and_then(|message| message.as_str()))
                .map(str::to_string)
        })
        .unwrap_or_else(|| body_text.to_string())
}

/// Classify HTTP status codes into provider errors with optional rate-limit hints.
pub fn classify_error_with_rate_limits(
    status: u16,
    message: &str,
    rate_limits: &crate::providers::normalization::RateLimitInfo,
) -> ProviderError {
    let message_lower = message.to_ascii_lowercase();
    match status {
        429 => ProviderError::RateLimited {
            retry_after: rate_limits.retry_after,
            details: message.to_string(),
        },
        413 if message_lower.contains("rate_limit_exceeded")
            || message_lower.contains("tokens per minute")
            || message_lower.contains("tpm") =>
        {
            ProviderError::RateLimited {
                retry_after: rate_limits.retry_after,
                details: message.to_string(),
            }
        }
        401 | 403 => ProviderError::Auth(message.to_string()),
        400 => ProviderError::Other(format!("Bad request: {}", message)),
        s if s >= 500 => ProviderError::Other(format!("Upstream {}: {}", s, message)),
        _ => ProviderError::Other(format!("HTTP {}: {}", status, message)),
    }
}

/// Parse usage metadata from an OpenAI-compatible chat response, supporting both
/// OpenAI's `prompt_tokens_details.cached_tokens` and DeepSeek's `prompt_cache_hit_tokens`.
pub(crate) fn parse_openai_usage(u: &serde_json::Value) -> ProviderUsage {
    let prompt_tokens = u.get("prompt_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let completion_tokens = u
        .get("completion_tokens")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let total_tokens = u.get("total_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let prompt_cache_hit_tokens = u
        .get("prompt_cache_hit_tokens")
        .and_then(|v| v.as_u64())
        .or_else(|| {
            u.get("prompt_tokens_details")
                .and_then(|details| details.get("cached_tokens"))
                .and_then(|v| v.as_u64())
        })
        .map(|v| v as u32);
    let prompt_cache_miss_tokens = u
        .get("prompt_cache_miss_tokens")
        .and_then(|v| v.as_u64())
        .map(|v| v as u32)
        .or_else(|| prompt_cache_hit_tokens.map(|cached| prompt_tokens.saturating_sub(cached)));
    let reasoning_tokens = u
        .get("completion_tokens_details")
        .and_then(|details| details.get("reasoning_tokens"))
        .and_then(|v| v.as_u64())
        .map(|v| v as u32);

    ProviderUsage {
        prompt_tokens,
        completion_tokens,
        total_tokens,
        prompt_cache_hit_tokens,
        prompt_cache_miss_tokens,
        reasoning_tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        OpenAiChatOptions, borrow_chat_messages, classify_sse_error, openai_chat_body,
        parse_openai_usage, parse_sse_line, should_retry_with_min_max_tokens, with_min_max_tokens,
    };
    use crate::api::openai::chat::{ChatMessage, ToolCall, ToolCallFunction};

    #[test]
    fn serialize_chat_messages_preserves_tool_call_context() {
        let messages = vec![
            ChatMessage {
                role: "assistant".into(),
                content: None,
                name: None,
                tool_calls: Some(vec![ToolCall {
                    id: "call_1".into(),
                    call_type: "function".into(),
                    function: ToolCallFunction {
                        name: "pwd".into(),
                        arguments: "{}".into(),
                    },
                }]),
                tool_call_id: None,
            },
            ChatMessage {
                role: "tool".into(),
                content: Some(serde_json::Value::String(
                    "/Users/kabudu/repositories/token-scavenger".into(),
                )),
                name: None,
                tool_calls: None,
                tool_call_id: Some("call_1".into()),
            },
        ];

        let serialized = serde_json::to_value(borrow_chat_messages(&messages)).unwrap();

        assert_eq!(serialized[0]["tool_calls"][0]["id"], "call_1");
        assert_eq!(serialized[0]["tool_calls"][0]["function"]["name"], "pwd");
        assert_eq!(serialized[1]["tool_call_id"], "call_1");
    }

    #[test]
    fn parse_sse_line_accepts_compact_and_spaced_data_prefixes() {
        assert_eq!(
            parse_sse_line("data:{\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}"),
            Some("{\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}")
        );
        assert_eq!(
            parse_sse_line("data: {\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}"),
            Some("{\"choices\":[{\"delta\":{\"content\":\"hi\"}}]}")
        );
        assert_eq!(parse_sse_line("data: [DONE]"), Some(""));
        assert_eq!(parse_sse_line("event: message"), None);
    }

    #[test]
    fn classifies_openrouter_stream_rate_limit_errors() {
        let error = classify_sse_error(&serde_json::json!({
            "error": {
                "message": "User Provided API Key Rate Limit Exceeded.",
                "code": 429,
                "type": "rate_limit_error"
            }
        }))
        .expect("embedded SSE error");

        assert!(matches!(
            error,
            crate::providers::traits::ProviderError::RateLimited { .. }
        ));
    }

    #[test]
    fn openai_chat_body_omits_absent_max_tokens() {
        let request = crate::api::openai::chat::NormalizedChatRequest {
            model: "model-a".into(),
            messages: vec![crate::api::openai::chat::ChatMessage {
                role: "user".into(),
                content: Some(serde_json::json!("hi")),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: true,
            stop: None,
            presence_penalty: None,
            frequency_penalty: None,
            user: None,
            response_format: None,
            tools: None,
            tool_choice: None,
        };

        let body = serde_json::to_value(openai_chat_body(
            &request,
            true,
            OpenAiChatOptions::default(),
        ))
        .unwrap();
        assert!(body.get("max_tokens").is_none());
        assert!(body.get("max_completion_tokens").is_none());
        assert_eq!(body["stream"], true);
        assert_eq!(body["stream_options"]["include_usage"], true);
    }

    #[test]
    fn openai_chat_body_uses_max_completion_tokens_when_requested() {
        let request = crate::api::openai::chat::NormalizedChatRequest {
            model: "gpt-5-mini".into(),
            messages: vec![crate::api::openai::chat::ChatMessage {
                role: "user".into(),
                content: Some(serde_json::json!("hi")),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            temperature: Some(0.7),
            top_p: Some(0.9),
            max_tokens: Some(256),
            stream: false,
            stop: None,
            presence_penalty: None,
            frequency_penalty: None,
            user: None,
            response_format: None,
            tools: None,
            tool_choice: None,
        };

        let body = serde_json::to_value(openai_chat_body(
            &request,
            false,
            OpenAiChatOptions {
                use_max_completion_tokens: true,
                omit_sampling_params: true,
            },
        ))
        .unwrap();
        assert!(body.get("max_tokens").is_none());
        assert_eq!(body["max_completion_tokens"], 256);
        assert!(body.get("temperature").is_none());
        assert!(body.get("top_p").is_none());
    }

    #[test]
    fn parse_openai_usage_extracts_cached_and_reasoning_tokens() {
        let usage = parse_openai_usage(&serde_json::json!({
            "prompt_tokens": 1000,
            "completion_tokens": 250,
            "total_tokens": 1250,
            "prompt_tokens_details": {
                "cached_tokens": 600
            },
            "completion_tokens_details": {
                "reasoning_tokens": 120
            }
        }));
        assert_eq!(usage.prompt_tokens, 1000);
        assert_eq!(usage.completion_tokens, 250);
        assert_eq!(usage.total_tokens, 1250);
        assert_eq!(usage.prompt_cache_hit_tokens, Some(600));
        assert_eq!(usage.prompt_cache_miss_tokens, Some(400));
        assert_eq!(usage.reasoning_tokens, Some(120));
    }

    #[test]
    fn retries_min_max_tokens_for_zero_limit_error() {
        let request = crate::api::openai::chat::NormalizedChatRequest {
            model: "openai/gpt-oss-120b".into(),
            messages: vec![crate::api::openai::chat::ChatMessage {
                role: "user".into(),
                content: Some(serde_json::json!("hi")),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: true,
            stop: None,
            presence_penalty: None,
            frequency_penalty: None,
            user: None,
            response_format: None,
            tools: None,
            tool_choice: None,
        };

        assert!(should_retry_with_min_max_tokens(
            &request,
            r#"{"error":{"message":"max_tokens must be at least 1, got 0"}}"#
        ));
        let retry_request = with_min_max_tokens(request);
        let body = serde_json::to_value(openai_chat_body(
            &retry_request,
            true,
            OpenAiChatOptions::default(),
        ))
        .unwrap();
        assert_eq!(body["max_tokens"], 1);
    }

    #[test]
    fn does_not_retry_negative_context_budget_error() {
        let request = crate::api::openai::chat::NormalizedChatRequest {
            model: "openai/gpt-oss-120b".into(),
            messages: vec![crate::api::openai::chat::ChatMessage {
                role: "user".into(),
                content: Some(serde_json::json!("hi")),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            temperature: None,
            top_p: None,
            max_tokens: None,
            stream: true,
            stop: None,
            presence_penalty: None,
            frequency_penalty: None,
            user: None,
            response_format: None,
            tools: None,
            tool_choice: None,
        };

        assert!(!should_retry_with_min_max_tokens(
            &request,
            r#"{"error":{"message":"max_tokens must be at least 1, got -504"}}"#
        ));
    }
}
