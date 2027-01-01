use crate::api::openai::chat::{
    ChatMessage, NormalizedChatRequest, ProviderChatResponse, ProviderUsage, ToolDefinition,
};
use crate::api::openai::embeddings::{
    EmbeddingData, NormalizedEmbeddingsRequest, ProviderEmbeddingsResponse,
};
use crate::config::schema::ProviderConfig;
use crate::discovery::curated::DiscoveredModel;
use crate::providers::http::ProviderHttp;
use crate::providers::normalization::ProviderCapabilities;
use crate::providers::shared;
use crate::providers::traits::*;
use async_trait::async_trait;
use reqwest::header::HeaderMap;
use url::Url;

/// Google AI Studio / Gemini API
///
/// Uses a completely different API format from OpenAI:
/// - Auth: x-goog-api-key header (NOT Bearer)
/// - Chat: POST /v1beta/models/{model}:generateContent
/// - Messages: contents[{role, parts[{text}]}] instead of messages[{role, content}]
/// - Model in URL path, not request body
/// - Streaming: :streamGenerateContent endpoint
/// - Response: candidates[].content.parts[].text instead of choices[].message.content
pub struct GoogleAdapter;

fn google_api_key_auth(config: &ProviderConfig) -> HeaderMap {
    let mut headers = HeaderMap::new();
    if let Some(ref key) = config.api_key {
        let header_name: reqwest::header::HeaderName = "x-goog-api-key".parse().unwrap();
        headers.insert(header_name, key.parse().unwrap());
    }
    headers.insert(
        reqwest::header::CONTENT_TYPE,
        "application/json".parse().unwrap(),
    );
    headers
}

fn google_generate_content_body(request: &NormalizedChatRequest) -> serde_json::Value {
    let contents = google_contents(&request.messages);

    let mut generation_config = serde_json::json!({
        "temperature": request.temperature,
        "topP": request.top_p,
        "stopSequences": request.stop,
    });
    if let Some(max_tokens) = request.max_tokens {
        generation_config["maxOutputTokens"] = serde_json::json!(max_tokens);
    }

    if request.response_format.is_some() {
        generation_config["responseMimeType"] = serde_json::json!("application/json");
    }

    let mut body = serde_json::json!({
        "contents": contents,
        "generationConfig": generation_config
    });

    if let Some(system_msg) = request.messages.iter().find(|m| m.role == "system")
        && let Some(text) = system_msg.content.as_ref().and_then(|c| c.as_str())
    {
        body["systemInstruction"] = serde_json::json!({
            "parts": [{"text": text}]
        });
    }

    if let Some(tools) = google_tools(&request.tools) {
        body["tools"] = tools;
    }

    if let Some(tool_config) = google_tool_config(&request.tool_choice) {
        body["toolConfig"] = tool_config;
    }

    body
}

/// Translate OpenAI-style message content into Gemini `parts`.
/// Plain strings become `{text}`. Multipart arrays keep `{text}` parts and
/// convert `{image_url}` parts into `{inlineData}` for `data:` URLs. Remote
/// HTTP(S) image URLs cannot be sent as bytes, so they fall back to their URL
/// as text rather than being silently dropped.
fn google_parts(content: &serde_json::Value) -> Vec<serde_json::Value> {
    if let Some(text) = content.as_str() {
        return vec![serde_json::json!({ "text": text })];
    }
    let Some(items) = content.as_array() else {
        return Vec::new();
    };
    let mut parts = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(|value| value.as_str());
        match kind {
            Some("text") => {
                if let Some(text) = item.get("text").and_then(|value| value.as_str()) {
                    parts.push(serde_json::json!({ "text": text }));
                }
            }
            Some("image_url") => {
                let url = item
                    .get("image_url")
                    .and_then(|value| {
                        value
                            .get("url")
                            .and_then(|url| url.as_str())
                            .or_else(|| value.as_str())
                    })
                    .unwrap_or("");
                if let Some((mime, data)) = split_data_url(url) {
                    parts.push(serde_json::json!({
                        "inlineData": { "mimeType": mime, "data": data }
                    }));
                } else if !url.is_empty() {
                    parts.push(serde_json::json!({ "text": url }));
                }
            }
            _ => {}
        }
    }
    parts
}

/// Split a `data:<mime>;base64,<data>` URL into its mime type and payload.
fn split_data_url(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("data:")?;
    let (mime, data) = rest.split_once(";base64,")?;
    if mime.is_empty() || data.is_empty() {
        return None;
    }
    Some((mime, data))
}

fn google_contents(messages: &[ChatMessage]) -> Vec<serde_json::Value> {
    let mut contents = Vec::new();
    let mut tool_call_names = std::collections::HashMap::new();

    for message in messages.iter().filter(|m| m.role != "system") {
        match message.role.as_str() {
            "assistant" => {
                let mut parts = Vec::new();
                // Text arrives either as a plain string or inside multipart
                // content blocks; image parts have no meaning in a model
                // reply, so only text survives here.
                if let Some(content) = message.content.as_ref() {
                    for part in google_parts(content) {
                        let is_nonempty_text = part
                            .get("text")
                            .and_then(|text| text.as_str())
                            .is_some_and(|text| !text.is_empty());
                        if is_nonempty_text {
                            parts.push(part);
                        }
                    }
                }
                if let Some(tool_calls) = message.tool_calls.as_ref() {
                    for tool_call in tool_calls {
                        tool_call_names
                            .insert(tool_call.id.clone(), tool_call.function.name.clone());
                        let args = serde_json::from_str::<serde_json::Value>(
                            &tool_call.function.arguments,
                        )
                        .unwrap_or_else(
                            |_| serde_json::json!({ "arguments": tool_call.function.arguments }),
                        );
                        parts.push(serde_json::json!({
                            "functionCall": {
                                "name": tool_call.function.name,
                                "args": args
                            }
                        }));
                    }
                }
                if !parts.is_empty() {
                    contents.push(serde_json::json!({
                        "role": "model",
                        "parts": parts
                    }));
                }
            }
            "tool" => {
                let name = message
                    .tool_call_id
                    .as_ref()
                    .and_then(|id| tool_call_names.get(id))
                    .cloned()
                    .or_else(|| message.tool_call_id.clone())
                    .unwrap_or_else(|| "tool_result".to_string());
                let response = message
                    .content
                    .as_ref()
                    .and_then(|content| {
                        content
                            .as_str()
                            .and_then(|text| serde_json::from_str::<serde_json::Value>(text).ok())
                            .or_else(|| Some(content.clone()))
                    })
                    .unwrap_or_else(|| serde_json::json!({}));
                contents.push(serde_json::json!({
                    "role": "user",
                    "parts": [{
                        "functionResponse": {
                            "name": name,
                            "response": { "content": response }
                        }
                    }]
                }));
            }
            _ => {
                let parts = message
                    .content
                    .as_ref()
                    .map(google_parts)
                    .unwrap_or_default();
                if !parts.is_empty() {
                    contents.push(serde_json::json!({
                        "role": "user",
                        "parts": parts
                    }));
                }
            }
        }
    }

    contents
}

fn google_tools(tools: &Option<Vec<ToolDefinition>>) -> Option<serde_json::Value> {
    let declarations = tools
        .as_ref()?
        .iter()
        .filter(|tool| tool.tool_type == "function")
        .map(|tool| {
            let mut declaration = serde_json::json!({
                "name": tool.function.name,
            });
            if let Some(description) = tool.function.description.as_ref() {
                declaration["description"] = serde_json::json!(description);
            }
            if let Some(parameters) = tool.function.parameters.as_ref() {
                declaration["parameters"] = parameters.clone();
            }
            declaration
        })
        .collect::<Vec<_>>();

    (!declarations.is_empty()).then(|| {
        serde_json::json!([{
            "functionDeclarations": declarations
        }])
    })
}

fn google_tool_config(tool_choice: &Option<serde_json::Value>) -> Option<serde_json::Value> {
    let choice = tool_choice.as_ref()?;
    let config = if let Some(choice) = choice.as_str() {
        match choice {
            "auto" => serde_json::json!({ "mode": "AUTO" }),
            "required" => serde_json::json!({ "mode": "ANY" }),
            "none" => serde_json::json!({ "mode": "NONE" }),
            _ => return None,
        }
    } else if choice.get("type").and_then(|value| value.as_str()) == Some("function") {
        let function_name = choice
            .get("function")
            .and_then(|function| function.get("name"))
            .and_then(|name| name.as_str())?;
        serde_json::json!({
            "mode": "ANY",
            "allowedFunctionNames": [function_name]
        })
    } else if choice.get("mode").is_some() || choice.get("allowedFunctionNames").is_some() {
        choice.clone()
    } else {
        return None;
    };

    Some(serde_json::json!({
        "functionCallingConfig": config
    }))
}

#[async_trait]
impl ProviderAdapter for GoogleAdapter {
    fn provider_id(&self) -> &'static str {
        "google"
    }
    fn display_name(&self) -> &'static str {
        "Google AI Studio"
    }
    fn supports_endpoint(&self, kind: &EndpointKind) -> bool {
        matches!(
            kind,
            EndpointKind::ChatCompletions | EndpointKind::ModelList | EndpointKind::Embeddings
        )
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::Header("x-goog-api-key".into())
    }
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            openai_compatible: false,
            has_quirks: true,
            quirks: vec![
                "Google Gemini uses a fundamentally different API format from OpenAI".into(),
                "Auth is via x-goog-api-key header, not Bearer token".into(),
                "Messages use contents[{role, parts[{text}]}] format".into(),
                "Model is in URL path, not request body".into(),
            ],
            supports_streaming: true,
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: Some("https://ai.google.dev/gemini-api/docs".into()),
        }
    }
    fn base_url(&self, config: &ProviderConfig) -> Url {
        shared::provider_base_url(
            "google",
            config,
            "https://generativelanguage.googleapis.com/v1beta",
        )
    }
    fn default_headers(&self, config: &ProviderConfig) -> HeaderMap {
        google_api_key_auth(config)
    }

    async fn discover_models(
        &self,
        ctx: &ProviderContext,
    ) -> Result<Vec<DiscoveredModel>, ProviderError> {
        let url = crate::providers::shared::with_trailing_slash(&ctx.base_url)
            .join("models")
            .map_err(|e| ProviderError::Other(e.to_string()))?;

        let config = ProviderConfig {
            id: "google".into(),
            api_key: ctx.api_key.clone(),
            ..Default::default()
        };

        let resp = ProviderHttp::get(&ctx.client, url, google_api_key_auth(&config)).await?;

        let status = resp.status();
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

        if !status.is_success() {
            return Err(ProviderError::Other(format!("Discovery failed: {}", body)));
        }

        let models = body
            .get("models")
            .and_then(|d| d.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|m| {
                        let name = m.get("name")?.as_str()?;
                        // Strip "models/" prefix
                        let model_id = name.strip_prefix("models/").unwrap_or(name).to_string();
                        let display = m
                            .get("displayName")
                            .and_then(|v| v.as_str())
                            .unwrap_or(&model_id);
                        let methods = m
                            .get("supportedGenerationMethods")
                            .and_then(|v| v.as_array());
                        let supports_chat = methods
                            .map(|arr| arr.iter().any(|m| m.as_str() == Some("generateContent")))
                            .unwrap_or(false);
                        let supports_embeddings = methods
                            .map(|arr| arr.iter().any(|m| m.as_str() == Some("embedContent")))
                            .unwrap_or(false);
                        if !supports_chat && !supports_embeddings {
                            return None;
                        }
                        let mut endpoint_compatibility = Vec::new();
                        if supports_chat {
                            endpoint_compatibility.push("chat".into());
                        }
                        if supports_embeddings {
                            endpoint_compatibility.push("embeddings".into());
                        }
                        Some(DiscoveredModel {
                            provider_id: "google".into(),
                            upstream_model_id: model_id.clone(),
                            display_name: Some(display.to_string()),
                            endpoint_compatibility,
                            context_window: m.get("inputTokenLimit").and_then(|v| v.as_u64()),
                            free_tier: true,
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        Ok(models)
    }

    async fn chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
    ) -> Result<ProviderChatResponse, ProviderError> {
        // Gemini uses POST /v1beta/models/{model}:generateContent
        let endpoint_path = format!("models/{}:generateContent", request.model);
        let url = crate::providers::shared::with_trailing_slash(&ctx.base_url)
            .join(&endpoint_path)
            .map_err(|e| ProviderError::Other(e.to_string()))?;

        let config = ProviderConfig {
            id: "google".into(),
            api_key: ctx.api_key.clone(),
            ..Default::default()
        };

        let body = google_generate_content_body(&request);

        let start = std::time::Instant::now();
        let resp =
            ProviderHttp::post_json(&ctx.client, url, google_api_key_auth(&config), &body).await?;
        let latency_ms = start.elapsed().as_millis() as i64;

        let status = resp.status();
        let response_body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

        if !status.is_success() {
            let msg = response_body
                .get("error")
                .and_then(|e| e.get("message"))
                .and_then(|m| m.as_str())
                .unwrap_or("unknown error");
            return Err(shared::classify_error(status.as_u16(), msg));
        }

        // Extract text from Gemini response
        let text = response_body
            .get("candidates")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("content"))
            .and_then(|c| c.get("parts"))
            .and_then(|p| p.as_array())
            .and_then(|arr| arr.first())
            .and_then(|p| p.get("text"))
            .and_then(|t| t.as_str())
            .map(|s| s.to_string());

        let finish_reason = response_body
            .get("candidates")
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("finishReason"))
            .and_then(|r| r.as_str())
            .map(|s| s.to_string());

        let usage = response_body.get("usageMetadata").map(|u| ProviderUsage {
            prompt_tokens: u
                .get("promptTokenCount")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            completion_tokens: u
                .get("candidatesTokenCount")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            total_tokens: u
                .get("totalTokenCount")
                .and_then(|v| v.as_u64())
                .unwrap_or(0) as u32,
            prompt_cache_hit_tokens: None,
            prompt_cache_miss_tokens: None,
            reasoning_tokens: None,
        });

        let model = response_body
            .get("modelVersion")
            .and_then(|v| v.as_str())
            .unwrap_or(&request.model)
            .to_string();

        Ok(ProviderChatResponse {
            provider_id: "google".into(),
            model_id: model,
            content: text,
            tool_calls: None,
            finish_reason: finish_reason.map(|r| {
                match r.as_str() {
                    "STOP" => "stop",
                    "MAX_TOKENS" => "length",
                    "SAFETY" => "content_filter",
                    _ => "stop",
                }
                .to_string()
            }),
            usage,
            latency_ms,
        })
    }

    async fn embeddings(
        &self,
        ctx: &ProviderContext,
        request: NormalizedEmbeddingsRequest,
    ) -> Result<ProviderEmbeddingsResponse, ProviderError> {
        let endpoint_path = format!("models/{}:embedContent", request.model);
        let url = crate::providers::shared::with_trailing_slash(&ctx.base_url)
            .join(&endpoint_path)
            .map_err(|e| ProviderError::Other(e.to_string()))?;

        let config = ProviderConfig {
            id: "google".into(),
            api_key: ctx.api_key.clone(),
            ..Default::default()
        };

        let mut all_embeddings = Vec::new();
        for (i, input) in request.input.iter().enumerate() {
            let body = serde_json::json!({
                "content": {
                    "parts": [{"text": input}]
                }
            });

            let start = std::time::Instant::now();
            let resp = ProviderHttp::post_json(
                &ctx.client,
                url.clone(),
                google_api_key_auth(&config),
                &body,
            )
            .await?;
            let _latency_ms = start.elapsed().as_millis() as i64;

            let response_body: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

            let values = response_body
                .get("embedding")
                .and_then(|e| e.get("values"))
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_f64()).collect::<Vec<f64>>())
                .unwrap_or_default();

            all_embeddings.push(EmbeddingData {
                object: "embedding".into(),
                index: i as u32,
                embedding: values,
            });
        }

        Ok(ProviderEmbeddingsResponse {
            provider_id: "google".into(),
            model_id: request.model.clone(),
            data: all_embeddings,
            usage: ProviderUsage {
                prompt_tokens: 0,
                completion_tokens: 0,
                total_tokens: 0,
                prompt_cache_hit_tokens: None,
                prompt_cache_miss_tokens: None,
                reasoning_tokens: None,
            },
            latency_ms: 0,
        })
    }

    async fn stream_chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
        tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
    ) -> Result<(), ProviderError> {
        // Gemini uses :streamGenerateContent instead of :generateContent
        let endpoint_path = format!("models/{}:streamGenerateContent", request.model);
        let url = crate::providers::shared::with_trailing_slash(&ctx.base_url)
            .join(&endpoint_path)
            .map_err(|e| ProviderError::Other(e.to_string()))?;

        let config = ProviderConfig {
            id: "google".into(),
            api_key: ctx.api_key.clone(),
            ..Default::default()
        };

        let body = google_generate_content_body(&request);

        let resp = ctx
            .client
            .post(url)
            .headers(google_api_key_auth(&config))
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
            return Err(shared::classify_error(status.as_u16(), &body_text));
        }

        let id = uuid::Uuid::new_v4().to_string();
        let created = chrono::Utc::now().timestamp();
        let model = request.model.clone();

        // Read SSE stream using byte-level line framing (avoids O(N^2) string copies
        // and preserves multi-byte UTF-8 characters split across network chunks).
        #[derive(serde::Deserialize)]
        struct GeminiStreamChunk {
            #[serde(default)]
            candidates: Vec<GeminiCandidate>,
            #[serde(rename = "usageMetadata")]
            usage_metadata: Option<GeminiUsageMetadata>,
        }
        #[derive(serde::Deserialize)]
        struct GeminiCandidate {
            content: Option<GeminiContent>,
            #[serde(rename = "finishReason")]
            finish_reason: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct GeminiContent {
            #[serde(default)]
            parts: Vec<GeminiPart>,
        }
        #[derive(serde::Deserialize)]
        struct GeminiPart {
            text: Option<String>,
        }
        #[derive(serde::Deserialize)]
        struct GeminiUsageMetadata {
            #[serde(rename = "promptTokenCount", default)]
            prompt_token_count: u32,
            #[serde(rename = "candidatesTokenCount", default)]
            candidates_token_count: u32,
            #[serde(rename = "totalTokenCount", default)]
            total_token_count: u32,
        }

        use futures::StreamExt;
        let mut stream = resp.bytes_stream();
        let mut buffer = bytes::BytesMut::with_capacity(4096);

        while let Some(chunk_result) = stream.next().await {
            let chunk =
                chunk_result.map_err(|e| ProviderError::Http(format!("Stream error: {}", e)))?;
            buffer.extend_from_slice(&chunk);

            while let Some(newline_pos) = buffer.iter().position(|&b| b == b'\n') {
                let raw_line = buffer.split_to(newline_pos + 1);
                let line = std::str::from_utf8(&raw_line)
                    .map(str::trim)
                    .unwrap_or_default();

                if line.is_empty() {
                    continue;
                }
                let Some(json_str) = line.strip_prefix("data:").map(str::trim) else {
                    continue;
                };
                if json_str.is_empty() || json_str == "[DONE]" {
                    let _ = tx.send(crate::api::openai::stream::StreamEvent::Done).await;
                    return Ok(());
                }

                if let Ok(data) = serde_json::from_str::<GeminiStreamChunk>(json_str) {
                    let first = data.candidates.into_iter().next();
                    let (text, finish_reason) = match first {
                        Some(c) => (
                            c.content
                                .and_then(|ct| ct.parts.into_iter().next())
                                .and_then(|p| p.text),
                            c.finish_reason,
                        ),
                        None => (None, None),
                    };

                    if text.is_some() || finish_reason.is_some() {
                        let _ = tx
                            .send(crate::api::openai::stream::StreamEvent::Chunk {
                                id: id.clone(),
                                created,
                                model: model.clone(),
                                delta: crate::api::openai::chat::StreamDelta {
                                    role: Some("assistant".into()),
                                    content: text,
                                },
                                finish_reason: finish_reason.map(|r| {
                                    match r.as_str() {
                                        "STOP" => "stop",
                                        "MAX_TOKENS" => "length",
                                        _ => &r,
                                    }
                                    .to_string()
                                }),
                            })
                            .await;
                    }

                    if let Some(usage) = data.usage_metadata {
                        let _ = tx
                            .send(crate::api::openai::stream::StreamEvent::Usage {
                                id: id.clone(),
                                created,
                                model: model.clone(),
                                prompt_tokens: usage.prompt_token_count,
                                completion_tokens: usage.candidates_token_count,
                                total_tokens: usage.total_token_count,
                            })
                            .await;
                    }
                }
            }
        }

        let _ = tx.send(crate::api::openai::stream::StreamEvent::Done).await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::openai::chat::{ChatMessage, NormalizedChatRequest};

    #[test]
    fn google_translation_preserves_optional_openai_fields() {
        let req = NormalizedChatRequest {
            model: "gemini-test".into(),
            messages: vec![
                ChatMessage {
                    role: "system".into(),
                    content: Some(serde_json::json!("Be terse")),
                    name: None,
                    tool_calls: None,
                    tool_call_id: None,
                },
                ChatMessage {
                    role: "user".into(),
                    content: Some(serde_json::json!("Hi")),
                    name: None,
                    tool_calls: None,
                    tool_call_id: None,
                },
            ],
            stream: false,
            temperature: Some(0.2),
            top_p: Some(0.9),
            max_tokens: Some(64),
            stop: Some(vec!["END".into()]),
            tools: Some(vec![crate::api::openai::chat::ToolDefinition {
                tool_type: "function".into(),
                function: crate::api::openai::chat::ToolFunction {
                    name: "lookup".into(),
                    description: Some("Lookup".into()),
                    parameters: Some(serde_json::json!({
                        "type": "object",
                        "properties": {
                            "query": { "type": "string" }
                        },
                        "required": ["query"]
                    })),
                },
            }]),
            tool_choice: Some(serde_json::json!({
                "type": "function",
                "function": { "name": "lookup" }
            })),
            response_format: Some(crate::api::openai::chat::ResponseFormat {
                format_type: "json_object".into(),
                json_schema: None,
            }),
            frequency_penalty: Some(0.1),
            presence_penalty: Some(0.1),
            user: Some("caller".into()),
        };

        let body = google_generate_content_body(&req);
        assert_eq!(body["systemInstruction"]["parts"][0]["text"], "Be terse");
        assert_eq!(body["contents"][0]["role"], "user");
        assert_eq!(
            body["generationConfig"]["responseMimeType"],
            "application/json"
        );
        assert_eq!(
            body["tools"][0]["functionDeclarations"][0]["name"],
            "lookup"
        );
        assert_eq!(
            body["tools"][0]["functionDeclarations"][0]["parameters"]["properties"]["query"]["type"],
            "string"
        );
        assert!(body["tools"][0].get("type").is_none());
        assert!(body["tools"][0].get("function").is_none());
        assert_eq!(
            body["toolConfig"]["functionCallingConfig"]["allowedFunctionNames"][0],
            "lookup"
        );
        assert_eq!(body["toolConfig"]["functionCallingConfig"]["mode"], "ANY");
    }

    #[test]
    fn google_translation_converts_image_parts_to_inline_data() {
        let req = NormalizedChatRequest {
            model: "gemini-test".into(),
            messages: vec![ChatMessage {
                role: "user".into(),
                content: Some(serde_json::json!([
                    {"type": "text", "text": "What colors?"},
                    {
                        "type": "image_url",
                        "image_url": {"url": "data:image/png;base64,iVBORw0KGgo="},
                    },
                    {
                        "type": "image_url",
                        "image_url": {"url": "https://example.com/photo.jpg"},
                    },
                ])),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            stream: false,
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: None,
            tools: None,
            tool_choice: None,
            response_format: None,
            frequency_penalty: None,
            presence_penalty: None,
            user: None,
        };

        let body = google_generate_content_body(&req);
        let parts = body["contents"][0]["parts"].as_array().unwrap();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0]["text"], "What colors?");
        assert_eq!(parts[1]["inlineData"]["mimeType"], "image/png");
        assert_eq!(parts[1]["inlineData"]["data"], "iVBORw0KGgo=");
        // Remote URLs cannot be sent as bytes; they degrade to text.
        assert_eq!(parts[2]["text"], "https://example.com/photo.jpg");
    }

    #[test]
    fn google_translation_keeps_assistant_text_from_multipart_content() {
        let req = NormalizedChatRequest {
            model: "gemini-test".into(),
            messages: vec![ChatMessage {
                role: "assistant".into(),
                content: Some(serde_json::json!([
                    {"type": "text", "text": "Seen."},
                    {
                        "type": "image_url",
                        "image_url": {"url": "data:image/png;base64,iVBORw0KGgo="},
                    },
                ])),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            }],
            stream: false,
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: None,
            tools: None,
            tool_choice: None,
            response_format: None,
            frequency_penalty: None,
            presence_penalty: None,
            user: None,
        };

        let body = google_generate_content_body(&req);
        let parts = body["contents"][0]["parts"].as_array().unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0]["text"], "Seen.");
    }

    #[test]
    fn google_translation_converts_tool_messages_to_function_responses() {
        let req = NormalizedChatRequest {
            model: "gemini-test".into(),
            messages: vec![
                ChatMessage {
                    role: "user".into(),
                    content: Some(serde_json::json!("Check pwd")),
                    name: None,
                    tool_calls: None,
                    tool_call_id: None,
                },
                ChatMessage {
                    role: "assistant".into(),
                    content: None,
                    name: None,
                    tool_calls: Some(vec![crate::api::openai::chat::ToolCall {
                        id: "call_1".into(),
                        call_type: "function".into(),
                        function: crate::api::openai::chat::ToolCallFunction {
                            name: "pwd".into(),
                            arguments: "{}".into(),
                        },
                    }]),
                    tool_call_id: None,
                },
                ChatMessage {
                    role: "tool".into(),
                    content: Some(serde_json::json!("{\"path\":\"/tmp\"}")),
                    name: None,
                    tool_calls: None,
                    tool_call_id: Some("call_1".into()),
                },
            ],
            stream: false,
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: None,
            tools: None,
            tool_choice: None,
            response_format: None,
            frequency_penalty: None,
            presence_penalty: None,
            user: None,
        };

        let body = google_generate_content_body(&req);
        assert_eq!(body["contents"][1]["role"], "model");
        assert_eq!(
            body["contents"][1]["parts"][0]["functionCall"]["name"],
            "pwd"
        );
        assert_eq!(body["contents"][2]["role"], "user");
        assert_eq!(
            body["contents"][2]["parts"][0]["functionResponse"]["name"],
            "pwd"
        );
        assert!(
            body["contents"]
                .as_array()
                .unwrap()
                .iter()
                .all(|content| content["role"] != "tool")
        );
    }
}
