//! Built-in provider adapters sharing standard OpenAI-compatible or custom HTTP wiring.
//!
//! Standard OpenAI-compatible providers are declared with `openai_compat_provider!`
//! to keep capabilities, base URLs, and discovery behavior declarative without
//! duplicating trait boilerplate. Providers with custom protocols or request headers
//! (`OpenRouterAdapter`, `ZaiAdapter`, `CohereAdapter`) implement `ProviderAdapter`
//! directly.

use crate::api::openai::chat::{NormalizedChatRequest, ProviderChatResponse, ProviderUsage};
use crate::api::openai::embeddings::{NormalizedEmbeddingsRequest, ProviderEmbeddingsResponse};
use crate::config::schema::ProviderConfig;
use crate::discovery::curated::DiscoveredModel;
use crate::providers::http::{ProviderHttp, bearer_auth};
use crate::providers::normalization::ProviderCapabilities;
use crate::providers::shared;
use crate::providers::traits::*;
use async_trait::async_trait;
use reqwest::header::HeaderMap;
use url::Url;

/// Declarative generator for standard Bearer-authenticated OpenAI-compatible providers.
macro_rules! openai_compat_provider {
    (
        $(#[$meta:meta])*
        pub struct $name:ident {
            id: $id:expr,
            display_name: $display:expr,
            default_base_url: $base_url:expr,
            supports_embeddings_endpoint: $supports_embeddings_endpoint:expr,
            embeddings_error: $embeddings_error:expr,
            discover: $discover_mode:ident,
            capabilities: {
                has_quirks: $has_quirks:expr,
                quirks: [$($quirk:expr),* $(,)?],
                supports_tools: $supports_tools:expr,
                supports_json_mode: $supports_json_mode:expr,
                supports_vision: $supports_vision:expr,
                docs_url: $docs_url:expr,
            },
        }
    ) => {
        $(#[$meta])*
        pub struct $name;

        #[async_trait]
        impl ProviderAdapter for $name {
            fn provider_id(&self) -> &'static str {
                $id
            }
            fn display_name(&self) -> &'static str {
                $display
            }
            fn supports_endpoint(&self, kind: &EndpointKind) -> bool {
                match kind {
                    EndpointKind::ChatCompletions | EndpointKind::ModelList => true,
                    EndpointKind::Embeddings => $supports_embeddings_endpoint,
                }
            }
            fn auth_kind(&self) -> AuthKind {
                AuthKind::Bearer
            }
            fn capabilities(&self) -> ProviderCapabilities {
                ProviderCapabilities {
                    openai_compatible: true,
                    has_quirks: $has_quirks,
                    quirks: vec![$($quirk.into()),*],
                    supports_streaming: true,
                    supports_tools: $supports_tools,
                    supports_json_mode: $supports_json_mode,
                    supports_vision: $supports_vision,
                    docs_url: Some($docs_url.into()),
                }
            }
            fn base_url(&self, config: &ProviderConfig) -> Url {
                shared::provider_base_url($id, config, $base_url)
            }
            fn default_headers(&self, config: &ProviderConfig) -> HeaderMap {
                bearer_auth(config)
            }
            async fn discover_models(
                &self,
                ctx: &ProviderContext,
            ) -> Result<Vec<DiscoveredModel>, ProviderError> {
                openai_compat_provider!(@discover $discover_mode, ctx, $id)
            }
            async fn chat_completions(
                &self,
                ctx: &ProviderContext,
                request: NormalizedChatRequest,
            ) -> Result<ProviderChatResponse, ProviderError> {
                shared::openai_chat_completions(ctx, request, $id).await
            }
            async fn embeddings(
                &self,
                _ctx: &ProviderContext,
                _request: NormalizedEmbeddingsRequest,
            ) -> Result<ProviderEmbeddingsResponse, ProviderError> {
                Err(ProviderError::UnsupportedFeature($embeddings_error.into()))
            }
            async fn stream_chat_completions(
                &self,
                ctx: &ProviderContext,
                request: NormalizedChatRequest,
                tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
            ) -> Result<(), ProviderError> {
                shared::openai_stream_completions(ctx, request, $id, tx).await
            }
        }
    };
    (@discover openai_free, $ctx:expr, $id:expr) => {
        shared::openai_discover_models($ctx, $id).await
    };
    (@discover openai_paid, $ctx:expr, $id:expr) => {{
        let mut models = shared::openai_discover_models($ctx, $id).await?;
        for model in &mut models {
            model.free_tier = false;
        }
        Ok(models)
    }};
    (@discover curated_only, $ctx:expr, $_id:expr) => {{
        let _ = $ctx;
        Ok(vec![])
    }};
}

// ============================================================================
// STANDARD OPENAI-COMPATIBLE PROVIDERS
// ============================================================================

openai_compat_provider! {
    /// Cerebras — OpenAI-compatible free inference.
    pub struct CerebrasAdapter {
        id: "cerebras",
        display_name: "Cerebras",
        default_base_url: "https://api.cerebras.ai/v1",
        supports_embeddings_endpoint: false,
        embeddings_error: "Cerebras does not support embeddings",
        discover: openai_free,
        capabilities: {
            has_quirks: true,
            quirks: [
                "Response includes extra time_info field",
                "Rate limits per model: 30 RPM / 64K TPM",
            ],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: false,
            docs_url: "https://inference-docs.cerebras.ai",
        },
    }
}

openai_compat_provider! {
    /// NVIDIA NIM — OpenAI-compatible inference at build.nvidia.com.
    pub struct NvidiaAdapter {
        id: "nvidia",
        display_name: "NVIDIA NIM",
        default_base_url: "https://integrate.api.nvidia.com/v1",
        supports_embeddings_endpoint: false,
        embeddings_error: "NVIDIA does not support embeddings",
        discover: openai_free,
        capabilities: {
            has_quirks: true,
            quirks: [
                "Model format: author/model-name e.g. meta/llama-3.1-8b-instruct",
            ],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: "https://build.nvidia.com/docs",
        },
    }
}

openai_compat_provider! {
    /// Mistral AI — OpenAI-compatible inference.
    pub struct MistralAdapter {
        id: "mistral",
        display_name: "Mistral AI",
        default_base_url: "https://api.mistral.ai/v1",
        supports_embeddings_endpoint: false,
        embeddings_error: "Mistral embeddings not implemented",
        discover: openai_free,
        capabilities: {
            has_quirks: false,
            quirks: [],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: "https://docs.mistral.ai",
        },
    }
}

openai_compat_provider! {
    /// SiliconFlow — OpenAI-compatible inference.
    pub struct SiliconFlowAdapter {
        id: "siliconflow",
        display_name: "SiliconFlow",
        default_base_url: "https://api.siliconflow.cn/v1",
        supports_embeddings_endpoint: true,
        embeddings_error: "SiliconFlow embeddings not implemented",
        discover: openai_free,
        capabilities: {
            has_quirks: false,
            quirks: [],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: "https://docs.siliconflow.cn",
        },
    }
}

openai_compat_provider! {
    /// Cloudflare Workers AI — OpenAI-compatible endpoint (account ID in base_url).
    pub struct CloudflareAdapter {
        id: "cloudflare",
        display_name: "Cloudflare Workers AI",
        default_base_url: "https://api.cloudflare.com/client/v4/accounts/YOUR_ACCOUNT_ID/ai/v1",
        supports_embeddings_endpoint: false,
        embeddings_error: "Cloudflare embeddings not implemented",
        discover: curated_only,
        capabilities: {
            has_quirks: true,
            quirks: [
                "Base URL must include account_id",
                "Free tier: 10k neurons/day",
                "Rate limit: 300 req/min for text gen",
            ],
            supports_tools: false,
            supports_json_mode: false,
            supports_vision: false,
            docs_url: "https://developers.cloudflare.com/workers-ai",
        },
    }
}

openai_compat_provider! {
    /// GitHub Models (via models.inference.ai.azure.com).
    pub struct GitHubModelsAdapter {
        id: "github-models",
        display_name: "GitHub Models",
        default_base_url: "https://models.inference.ai.azure.com",
        supports_embeddings_endpoint: false,
        embeddings_error: "GitHub Models embeddings not implemented",
        discover: curated_only,
        capabilities: {
            has_quirks: true,
            quirks: [
                "Uses GitHub PAT (models:read scope) as Bearer token",
                "Free tier: 15 req/min low, 10 req/min high",
                "Model format: author/model (e.g. openai/gpt-4o-mini)",
            ],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: "https://docs.github.com/en/github-models",
        },
    }
}

openai_compat_provider! {
    /// HuggingFace Serverless Inference API.
    pub struct HuggingFaceAdapter {
        id: "huggingface",
        display_name: "HuggingFace",
        default_base_url: "https://api-inference.huggingface.co/v1",
        supports_embeddings_endpoint: false,
        embeddings_error: "HuggingFace embeddings not implemented",
        discover: curated_only,
        capabilities: {
            has_quirks: true,
            quirks: [
                "Rate limit: 1000 req/day free, 20000 req/day PRO",
                "Model format: author/model-id",
                "CPU inference for most models",
            ],
            supports_tools: false,
            supports_json_mode: false,
            supports_vision: false,
            docs_url: "https://huggingface.co/docs/api-inference",
        },
    }
}

openai_compat_provider! {
    /// DeepSeek — OpenAI-compatible paid fallback inference.
    pub struct DeepSeekAdapter {
        id: "deepseek",
        display_name: "DeepSeek",
        default_base_url: "https://api.deepseek.com",
        supports_embeddings_endpoint: false,
        embeddings_error: "DeepSeek does not support embeddings in TokenScavenger",
        discover: openai_paid,
        capabilities: {
            has_quirks: true,
            quirks: [
                "OpenAI-compatible base URL omits /v1 by default",
                "deepseek-chat and deepseek-reasoner are legacy compatibility aliases",
            ],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: false,
            docs_url: "https://api-docs.deepseek.com/",
        },
    }
}

openai_compat_provider! {
    /// xAI — OpenAI-compatible paid fallback inference for Grok models.
    pub struct XaiAdapter {
        id: "xai",
        display_name: "xAI (Grok)",
        default_base_url: "https://api.x.ai/v1",
        supports_embeddings_endpoint: false,
        embeddings_error: "xAI does not support embeddings in TokenScavenger",
        discover: openai_paid,
        capabilities: {
            has_quirks: true,
            quirks: [
                "Chat completions are a legacy-compatible endpoint; new xAI features may appear on Responses first",
                "Reasoning models reject some classic chat parameters such as stop or penalties",
            ],
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: "https://docs.x.ai/docs/api-reference",
        },
    }
}

// ============================================================================
// CUSTOM-DISCOVERY / CUSTOM-PROTOCOL PROVIDERS
// ============================================================================

/// OpenRouter - free models via `openrouter/free` or a `:free` suffix
/// Base: https://openrouter.ai/api/v1
/// Auth: Bearer token
/// Extra headers: HTTP-Referer, X-Title (optional, for rankings)
pub struct OpenRouterAdapter;

#[async_trait]
impl ProviderAdapter for OpenRouterAdapter {
    fn provider_id(&self) -> &'static str {
        "openrouter"
    }
    fn display_name(&self) -> &'static str {
        "OpenRouter (Free)"
    }
    fn supports_endpoint(&self, kind: &EndpointKind) -> bool {
        matches!(
            kind,
            EndpointKind::ChatCompletions | EndpointKind::ModelList
        )
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::Bearer
    }
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            openai_compatible: true,
            has_quirks: true,
            quirks: vec![
                "openrouter/free dynamically selects an available free model".into(),
                "Free models use :free suffix".into(),
                "Supports model fallback via models[] array".into(),
            ],
            supports_streaming: true,
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: Some("https://openrouter.ai/docs".into()),
        }
    }
    fn base_url(&self, config: &ProviderConfig) -> Url {
        shared::provider_base_url("openrouter", config, "https://openrouter.ai/api/v1")
    }
    fn default_headers(&self, config: &ProviderConfig) -> HeaderMap {
        let mut headers = bearer_auth(config);
        // OpenRouter recommends these headers for attribution in rankings
        let referer: reqwest::header::HeaderName = "HTTP-Referer".parse().unwrap();
        let title: reqwest::header::HeaderName = "X-Title".parse().unwrap();
        headers.insert(referer, "https://tokenscavenger.local".parse().unwrap());
        headers.insert(title, "TokenScavenger".parse().unwrap());
        headers
    }
    async fn discover_models(
        &self,
        ctx: &ProviderContext,
    ) -> Result<Vec<DiscoveredModel>, ProviderError> {
        let url = crate::providers::shared::with_trailing_slash(&ctx.base_url)
            .join("models")
            .map_err(|e| ProviderError::Other(e.to_string()))?;

        let config = ProviderConfig {
            id: "openrouter".into(),
            api_key: ctx.api_key.clone(),
            ..Default::default()
        };

        let resp = ProviderHttp::get(&ctx.client, url, bearer_auth(&config)).await?;
        let status = resp.status();
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| ProviderError::MalformedResponse(e.to_string()))?;

        if !status.is_success() {
            return Err(ProviderError::Other(format!("Discovery failed: {body}")));
        }

        let entries = body
            .get("data")
            .and_then(|data| data.as_array())
            .cloned()
            .unwrap_or_default();
        // Fail open when the payload carries no pricing info at all
        // (fixtures, proxies): preserve the previous keep-everything behavior.
        let has_pricing = entries
            .iter()
            .any(|entry| entry.get("pricing").and_then(|p| p.get("prompt")).is_some());
        Ok(entries
            .iter()
            .filter_map(|entry| {
                let id = entry.get("id")?.as_str()?;
                if has_pricing && !is_openrouter_free_model(id, entry.get("pricing")) {
                    return None;
                }
                Some(DiscoveredModel {
                    provider_id: "openrouter".into(),
                    upstream_model_id: id.to_string(),
                    display_name: Some(id.to_string()),
                    endpoint_compatibility: vec!["chat".into()],
                    context_window: entry.get("context_length").and_then(|value| value.as_u64()),
                    free_tier: true,
                })
            })
            .collect())
    }
    async fn chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
    ) -> Result<ProviderChatResponse, ProviderError> {
        shared::openai_chat_completions(ctx, request, "openrouter").await
    }
    async fn embeddings(
        &self,
        _ctx: &ProviderContext,
        _request: NormalizedEmbeddingsRequest,
    ) -> Result<ProviderEmbeddingsResponse, ProviderError> {
        Err(ProviderError::UnsupportedFeature(
            "OpenRouter does not support embeddings".into(),
        ))
    }

    async fn stream_chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
        tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
    ) -> Result<(), ProviderError> {
        shared::openai_stream_completions(ctx, request, "openrouter", tx).await
    }
}

/// True when an OpenRouter `/models` entry is a free model: the stable
/// `openrouter/free` router, any `:free`-suffixed variant, or a zero-price
/// `pricing.prompt` ("0" string or 0 number).
fn is_openrouter_free_model(id: &str, pricing: Option<&serde_json::Value>) -> bool {
    if id == "openrouter/free" || id.ends_with(":free") {
        return true;
    }
    let Some(pricing) = pricing else {
        return false;
    };
    match pricing.get("prompt") {
        Some(serde_json::Value::String(price)) => price == "0",
        Some(serde_json::Value::Number(price)) => price.as_f64() == Some(0.0),
        _ => false,
    }
}

/// Zhipu AI / Z AI — mostly OpenAI-compatible but path is /api/paas/v4/
/// Base: https://open.bigmodel.cn/api/paas/v4
/// Auth: Bearer token
pub struct ZaiAdapter;

#[async_trait]
impl ProviderAdapter for ZaiAdapter {
    fn provider_id(&self) -> &'static str {
        "zai"
    }
    fn display_name(&self) -> &'static str {
        "Z AI / Zhipu"
    }
    fn supports_endpoint(&self, kind: &EndpointKind) -> bool {
        matches!(
            kind,
            EndpointKind::ChatCompletions | EndpointKind::ModelList
        )
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::Bearer
    }
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            openai_compatible: false,
            has_quirks: true,
            quirks: vec![
                "Uses /api/paas/v4/ path instead of /v1/".into(),
                "Extra params: thinking, tool_stream, do_sample".into(),
                "No /v1/models endpoint".into(),
            ],
            supports_streaming: true,
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: Some("https://open.bigmodel.cn/dev/api".into()),
        }
    }
    fn base_url(&self, config: &ProviderConfig) -> Url {
        shared::provider_base_url("zai", config, "https://open.bigmodel.cn/api/paas/v4")
    }
    fn default_headers(&self, config: &ProviderConfig) -> HeaderMap {
        bearer_auth(config)
    }
    async fn discover_models(
        &self,
        _ctx: &ProviderContext,
    ) -> Result<Vec<DiscoveredModel>, ProviderError> {
        // ZAI has no /models endpoint; return curated catalog
        Ok(vec![
            DiscoveredModel {
                provider_id: "zai".into(),
                upstream_model_id: "glm-5.1".into(),
                display_name: Some("GLM 5.1".into()),
                endpoint_compatibility: vec!["chat".into()],
                context_window: Some(200000),
                free_tier: false,
            },
            DiscoveredModel {
                provider_id: "zai".into(),
                upstream_model_id: "glm-4.7-flash".into(),
                display_name: Some("GLM 4.7 Flash".into()),
                endpoint_compatibility: vec!["chat".into()],
                context_window: Some(200000),
                free_tier: true,
            },
            DiscoveredModel {
                provider_id: "zai".into(),
                upstream_model_id: "glm-4-flash-250414".into(),
                display_name: Some("GLM 4 Flash".into()),
                endpoint_compatibility: vec!["chat".into()],
                context_window: Some(128000),
                free_tier: true,
            },
        ])
    }
    async fn chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
    ) -> Result<ProviderChatResponse, ProviderError> {
        shared::openai_chat_completions(ctx, request, "zai").await
    }
    async fn embeddings(
        &self,
        _ctx: &ProviderContext,
        _request: NormalizedEmbeddingsRequest,
    ) -> Result<ProviderEmbeddingsResponse, ProviderError> {
        Err(ProviderError::UnsupportedFeature(
            "ZAI embeddings not implemented".into(),
        ))
    }

    async fn stream_chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
        tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
    ) -> Result<(), ProviderError> {
        shared::openai_stream_completions(ctx, request, "zai", tx).await
    }
}

/// Cohere API — NOT OpenAI-compatible
/// Uses v2/chat endpoint with different response format
/// Base: https://api.cohere.com
/// Auth: Bearer token
/// SSE with named events for streaming
pub struct CohereAdapter;

#[async_trait]
impl ProviderAdapter for CohereAdapter {
    fn provider_id(&self) -> &'static str {
        "cohere"
    }
    fn display_name(&self) -> &'static str {
        "Cohere"
    }
    fn supports_endpoint(&self, kind: &EndpointKind) -> bool {
        matches!(
            kind,
            EndpointKind::ChatCompletions | EndpointKind::ModelList
        )
    }
    fn auth_kind(&self) -> AuthKind {
        AuthKind::Bearer
    }
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            openai_compatible: false,
            has_quirks: true,
            quirks: vec![
                "Uses /v2/chat endpoint (not /v1/chat/completions)".into(),
                "Content is array of {type, text} objects".into(),
                "SSE uses named event types (message-start, content-delta, etc.)".into(),
                "Free trial: 1000 calls/month, 20 req/min".into(),
            ],
            supports_streaming: true,
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: Some("https://docs.cohere.com".into()),
        }
    }
    fn base_url(&self, config: &ProviderConfig) -> Url {
        shared::provider_base_url("cohere", config, "https://api.cohere.com")
    }
    fn default_headers(&self, config: &ProviderConfig) -> HeaderMap {
        bearer_auth(config)
    }
    async fn discover_models(
        &self,
        _ctx: &ProviderContext,
    ) -> Result<Vec<DiscoveredModel>, ProviderError> {
        Ok(vec![
            DiscoveredModel {
                provider_id: "cohere".into(),
                upstream_model_id: "command-a-03-2025".into(),
                display_name: Some("Command A".into()),
                endpoint_compatibility: vec!["chat".into()],
                context_window: Some(256000),
                free_tier: true,
            },
            DiscoveredModel {
                provider_id: "cohere".into(),
                upstream_model_id: "command-r7b-12-2024".into(),
                display_name: Some("Command R7B".into()),
                endpoint_compatibility: vec!["chat".into()],
                context_window: Some(128000),
                free_tier: true,
            },
        ])
    }
    async fn chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
    ) -> Result<ProviderChatResponse, ProviderError> {
        let url = crate::providers::shared::with_trailing_slash(&ctx.base_url)
            .join("v2/chat")
            .map_err(|e| ProviderError::Other(e.to_string()))?;

        let config = ProviderConfig {
            id: "cohere".into(),
            api_key: ctx.api_key.clone(),
            ..Default::default()
        };

        let body = serde_json::json!({
            "model": request.model,
            "messages": request.messages.iter().map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content.as_ref().and_then(|c| c.as_str()).unwrap_or(""),
                })
            }).collect::<Vec<_>>(),
            "stream": false,
            "max_tokens": request.max_tokens,
            "temperature": request.temperature.unwrap_or(0.3),
            "p": request.top_p,
            "frequency_penalty": request.frequency_penalty,
            "presence_penalty": request.presence_penalty,
            "stop_sequences": request.stop,
        });

        let start = std::time::Instant::now();
        let resp = ProviderHttp::post_json(&ctx.client, url, bearer_auth(&config), &body).await?;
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

        let text = response_body
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(|c| c.as_array())
            .and_then(|arr| arr.first())
            .and_then(|c| c.get("text"))
            .and_then(|t| t.as_str())
            .map(|s| s.to_string());

        let finish_reason = response_body
            .get("finish_reason")
            .and_then(|r| r.as_str())
            .map(|r| {
                match r {
                    "COMPLETE" => "stop",
                    "MAX_TOKENS" => "length",
                    "TOOL_CALL" => "tool_calls",
                    _ => "stop",
                }
                .to_string()
            });

        let usage = response_body
            .get("usage")
            .and_then(|u| u.get("tokens"))
            .map(|t| ProviderUsage {
                prompt_tokens: t.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                completion_tokens: t.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0)
                    as u32,
                total_tokens: t.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32
                    + t.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                prompt_cache_hit_tokens: None,
                prompt_cache_miss_tokens: None,
                reasoning_tokens: None,
            });

        Ok(ProviderChatResponse {
            provider_id: "cohere".into(),
            model_id: request.model.clone(),
            content: text,
            tool_calls: None,
            finish_reason,
            usage,
            latency_ms,
        })
    }
    async fn embeddings(
        &self,
        _ctx: &ProviderContext,
        _request: NormalizedEmbeddingsRequest,
    ) -> Result<ProviderEmbeddingsResponse, ProviderError> {
        Err(ProviderError::UnsupportedFeature(
            "Cohere embeddings not implemented".into(),
        ))
    }

    async fn stream_chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
        tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
    ) -> Result<(), ProviderError> {
        shared::openai_stream_completions(ctx, request, "cohere", tx).await
    }
}

#[cfg(test)]
mod tests {
    use super::is_openrouter_free_model;

    #[test]
    fn openrouter_free_filter_keeps_routers_and_zero_price_models() {
        assert!(is_openrouter_free_model("openrouter/free", None));
        assert!(is_openrouter_free_model(
            "meta-llama/llama-3.3-70b-instruct:free",
            None
        ));
        assert!(is_openrouter_free_model(
            "qwen/qwen3-coder:free",
            Some(&serde_json::json!({"prompt": "0", "completion": "0"}))
        ));
        assert!(is_openrouter_free_model(
            "some/model",
            Some(&serde_json::json!({"prompt": "0"}))
        ));
        assert!(!is_openrouter_free_model(
            "anthropic/claude-sonnet-4",
            Some(&serde_json::json!({"prompt": "0.003"}))
        ));
        assert!(!is_openrouter_free_model("some/model", None));
        assert!(!is_openrouter_free_model(
            "some/model",
            Some(&serde_json::json!({}))
        ));
    }
}
