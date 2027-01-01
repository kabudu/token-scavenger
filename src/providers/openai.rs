//! OpenAI — official paid-fallback provider adapter.
//!
//! Base URL: `https://api.openai.com/v1`
//! Auth: `Authorization: Bearer <OPENAI_API_KEY>`
//! Endpoints: Chat Completions (including streaming SSE), Embeddings, Model List.

use crate::api::openai::chat::{NormalizedChatRequest, ProviderChatResponse};
use crate::api::openai::embeddings::{NormalizedEmbeddingsRequest, ProviderEmbeddingsResponse};
use crate::config::schema::ProviderConfig;
use crate::discovery::curated::DiscoveredModel;
use crate::providers::http::bearer_auth;
use crate::providers::normalization::ProviderCapabilities;
use crate::providers::shared::{self, OpenAiChatOptions};
use crate::providers::traits::{
    AuthKind, EndpointKind, ProviderAdapter, ProviderContext, ProviderError,
};
use async_trait::async_trait;
use reqwest::header::HeaderMap;
use url::Url;

pub const DEFAULT_OPENAI_BASE_URL: &str = "https://api.openai.com/v1";

fn chat_options_for_model(model: &str) -> OpenAiChatOptions {
    OpenAiChatOptions {
        use_max_completion_tokens: true,
        omit_sampling_params: is_openai_reasoning_model(model),
    }
}

fn is_openai_reasoning_model(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();
    let base = lower
        .strip_prefix("ft:")
        .and_then(|rest| rest.split(':').next())
        .unwrap_or(lower.as_str());
    is_o_series_model(base)
        || base
            .strip_prefix("gpt-")
            .and_then(|rest| rest.as_bytes().first().copied())
            .is_some_and(|digit| digit.is_ascii_digit() && digit >= b'5')
}

/// OpenAI — paid fallback inference for GPT, o-series, and embedding models.
pub struct OpenAiAdapter;

#[async_trait]
impl ProviderAdapter for OpenAiAdapter {
    fn provider_id(&self) -> &'static str {
        "openai"
    }

    fn display_name(&self) -> &'static str {
        "OpenAI"
    }

    fn supports_endpoint(&self, kind: &EndpointKind) -> bool {
        matches!(
            kind,
            EndpointKind::ChatCompletions | EndpointKind::Embeddings | EndpointKind::ModelList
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
                "Paid fallback provider; requires free_only = false and routing.allow_paid_fallback = true".into(),
                "Sends max_completion_tokens instead of legacy max_tokens for GPT-5 and o-series compatibility".into(),
                "Reasoning models (o1/o3/o4/gpt-5) may reject unsupported sampling parameters such as temperature or penalties".into(),
            ],
            supports_streaming: true,
            supports_tools: true,
            supports_json_mode: true,
            supports_vision: true,
            docs_url: Some("https://platform.openai.com/docs/api-reference".into()),
        }
    }

    fn base_url(&self, config: &ProviderConfig) -> Url {
        shared::provider_base_url("openai", config, DEFAULT_OPENAI_BASE_URL)
    }

    fn default_headers(&self, config: &ProviderConfig) -> HeaderMap {
        bearer_auth(config)
    }

    async fn discover_models(
        &self,
        ctx: &ProviderContext,
    ) -> Result<Vec<DiscoveredModel>, ProviderError> {
        let models = shared::openai_discover_models(ctx, "openai").await?;
        Ok(filter_discovered_openai_models(models))
    }

    async fn chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
    ) -> Result<ProviderChatResponse, ProviderError> {
        let options = chat_options_for_model(&request.model);
        shared::openai_chat_completions_with_options(ctx, request, "openai", options).await
    }

    async fn embeddings(
        &self,
        ctx: &ProviderContext,
        request: NormalizedEmbeddingsRequest,
    ) -> Result<ProviderEmbeddingsResponse, ProviderError> {
        shared::openai_embeddings(ctx, request, "openai").await
    }

    async fn stream_chat_completions(
        &self,
        ctx: &ProviderContext,
        request: NormalizedChatRequest,
        tx: tokio::sync::mpsc::Sender<crate::api::openai::stream::StreamEvent>,
    ) -> Result<(), ProviderError> {
        let options = chat_options_for_model(&request.model);
        shared::openai_stream_completions_with_options(ctx, request, "openai", tx, options).await
    }
}

/// Filter and classify models returned by OpenAI's `/v1/models` endpoint so
/// non-chat/non-embedding endpoints (Whisper, TTS, DALL-E, image, realtime,
/// moderation, legacy completions) do not pollute routing.
pub(crate) fn filter_discovered_openai_models(
    models: Vec<DiscoveredModel>,
) -> Vec<DiscoveredModel> {
    models
        .into_iter()
        .filter_map(|mut model| {
            let endpoints = classify_openai_model(&model.upstream_model_id)?;
            model.endpoint_compatibility = endpoints;
            model.free_tier = false;
            Some(model)
        })
        .collect()
}

pub(crate) fn classify_openai_model(model_id: &str) -> Option<Vec<String>> {
    let lower = model_id.to_ascii_lowercase();
    if lower.starts_with("text-embedding-") {
        return Some(vec!["embeddings".into()]);
    }

    // Fine-tuned models use `ft:<base-model>:<org>:<name>:<id>`.
    let base = lower
        .strip_prefix("ft:")
        .and_then(|rest| rest.split(':').next())
        .unwrap_or(lower.as_str());

    if is_excluded_openai_endpoint(base) {
        return None;
    }

    if is_openai_chat_model(base) {
        Some(vec!["chat".into()])
    } else {
        None
    }
}

fn is_excluded_openai_endpoint(id: &str) -> bool {
    const EXCLUDED_PREFIXES: &[&str] = &[
        "whisper",
        "tts-",
        "dall-e",
        "gpt-image",
        "chatgpt-image",
        "sora",
        "omni-moderation",
        "text-moderation",
        "babbage",
        "davinci",
        "computer-use",
        "codex-",
        "gpt-realtime",
        "gpt-audio",
        "gpt-live",
        "gpt-transcribe",
    ];
    const EXCLUDED_SUBSTRINGS: &[&str] = &[
        "-realtime",
        "-audio",
        "-transcribe",
        "-tts",
        "-image",
        "-diarize",
        "-codex",
        "-instruct",
    ];

    EXCLUDED_PREFIXES
        .iter()
        .any(|prefix| id.starts_with(prefix))
        || EXCLUDED_SUBSTRINGS.iter().any(|needle| id.contains(needle))
}

fn is_openai_chat_model(id: &str) -> bool {
    id == "chat-latest"
        || id.starts_with("chatgpt-")
        || id
            .strip_prefix("gpt-")
            .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        || is_o_series_model(id)
}

fn is_o_series_model(id: &str) -> bool {
    let bytes = id.as_bytes();
    bytes.len() >= 2
        && bytes[0] == b'o'
        && bytes[1].is_ascii_digit()
        && (bytes.len() == 2 || bytes[2] == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn discovered(id: &str) -> DiscoveredModel {
        DiscoveredModel {
            provider_id: "openai".into(),
            upstream_model_id: id.into(),
            display_name: Some(id.into()),
            endpoint_compatibility: vec!["chat".into()],
            context_window: None,
            free_tier: true,
        }
    }

    #[test]
    fn classifies_openai_chat_and_embedding_models_and_filters_media_endpoints() {
        let input = vec![
            discovered("gpt-6.3-astra"),
            discovered("gpt-5.4-mini"),
            discovered("gpt-4.1"),
            discovered("gpt-4o-mini"),
            discovered("chat-latest"),
            discovered("o4-mini"),
            discovered("o3"),
            discovered("ft:gpt-4.1-mini:acme:custom:abc123"),
            discovered("text-embedding-3-small"),
            discovered("text-embedding-3-large"),
            discovered("whisper-1"),
            discovered("tts-1-hd"),
            discovered("dall-e-3"),
            discovered("gpt-image-2"),
            discovered("gpt-live-1.2"),
            discovered("gpt-transcribe"),
            discovered("gpt-realtime-2.1"),
            discovered("gpt-audio-1.5"),
            discovered("gpt-4o-mini-transcribe"),
            discovered("omni-moderation-latest"),
            discovered("babbage-002"),
            discovered("gpt-3.5-turbo-instruct"),
            discovered("gpt-5.3-codex"),
        ];

        let filtered = filter_discovered_openai_models(input);
        let summary: Vec<(&str, &[String], bool)> = filtered
            .iter()
            .map(|m| {
                (
                    m.upstream_model_id.as_str(),
                    m.endpoint_compatibility.as_slice(),
                    m.free_tier,
                )
            })
            .collect();

        assert_eq!(
            summary,
            vec![
                ("gpt-6.3-astra", &["chat".to_string()][..], false),
                ("gpt-5.4-mini", &["chat".to_string()][..], false),
                ("gpt-4.1", &["chat".to_string()][..], false),
                ("gpt-4o-mini", &["chat".to_string()][..], false),
                ("chat-latest", &["chat".to_string()][..], false),
                ("o4-mini", &["chat".to_string()][..], false),
                ("o3", &["chat".to_string()][..], false),
                (
                    "ft:gpt-4.1-mini:acme:custom:abc123",
                    &["chat".to_string()][..],
                    false
                ),
                (
                    "text-embedding-3-small",
                    &["embeddings".to_string()][..],
                    false
                ),
                (
                    "text-embedding-3-large",
                    &["embeddings".to_string()][..],
                    false
                ),
            ]
        );
    }

    #[test]
    fn openai_adapter_supports_chat_embeddings_and_models() {
        let adapter = OpenAiAdapter;
        assert_eq!(adapter.provider_id(), "openai");
        assert_eq!(adapter.display_name(), "OpenAI");
        assert!(adapter.supports_endpoint(&EndpointKind::ChatCompletions));
        assert!(adapter.supports_endpoint(&EndpointKind::Embeddings));
        assert!(adapter.supports_endpoint(&EndpointKind::ModelList));
        assert_eq!(
            adapter.base_url(&ProviderConfig::default()).as_str(),
            DEFAULT_OPENAI_BASE_URL
        );
        assert!(chat_options_for_model("gpt-6.3-astra").omit_sampling_params);
        assert!(chat_options_for_model("gpt-5.4-mini").omit_sampling_params);
        assert!(chat_options_for_model("o4-mini").omit_sampling_params);
        assert!(!chat_options_for_model("gpt-4.1-mini").omit_sampling_params);
        assert!(!chat_options_for_model("gpt-4o").omit_sampling_params);
    }
}
