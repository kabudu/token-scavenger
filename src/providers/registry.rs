use crate::app::state::AppState;
use crate::providers::traits::{EndpointKind, ProviderAdapter};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ProviderCatalogEntry {
    pub id: &'static str,
    pub display_name: &'static str,
    pub default_base_url: &'static str,
    pub free_only_default: bool,
    #[serde(skip)]
    pub aliases: &'static [&'static str],
    #[serde(skip)]
    pub is_local: bool,
}

pub const SUPPORTED_PROVIDERS: &[ProviderCatalogEntry] = &[
    ProviderCatalogEntry {
        id: "groq",
        display_name: "Groq",
        default_base_url: "https://api.groq.com/openai/v1",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "google",
        display_name: "Google AI Studio / Gemini",
        default_base_url: "https://generativelanguage.googleapis.com/v1beta",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "openrouter",
        display_name: "OpenRouter",
        default_base_url: "https://openrouter.ai/api/v1",
        free_only_default: true,
        aliases: &["openrouter-free"],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "cloudflare",
        display_name: "Cloudflare Workers AI",
        default_base_url: "",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "cerebras",
        display_name: "Cerebras",
        default_base_url: "https://api.cerebras.ai/v1",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "nvidia",
        display_name: "NVIDIA NIM",
        default_base_url: "https://integrate.api.nvidia.com/v1",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "cohere",
        display_name: "Cohere",
        default_base_url: "https://api.cohere.com",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "mistral",
        display_name: "Mistral AI",
        default_base_url: "https://api.mistral.ai/v1",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "github-models",
        display_name: "GitHub Models",
        default_base_url: "https://models.inference.ai.azure.com",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "huggingface",
        display_name: "Hugging Face Serverless Inference",
        default_base_url: "https://api-inference.huggingface.co/v1",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "zai",
        display_name: "Z AI / Zhipu AI",
        default_base_url: "https://open.bigmodel.cn/api/paas/v4",
        free_only_default: true,
        aliases: &["zhipu"],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "siliconflow",
        display_name: "SiliconFlow",
        default_base_url: "https://api.siliconflow.cn/v1",
        free_only_default: true,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "openai",
        display_name: "OpenAI",
        default_base_url: crate::providers::openai::DEFAULT_OPENAI_BASE_URL,
        free_only_default: false,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "deepseek",
        display_name: "DeepSeek",
        default_base_url: "https://api.deepseek.com",
        free_only_default: false,
        aliases: &[],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "xai",
        display_name: "xAI / Grok",
        default_base_url: "https://api.x.ai/v1",
        free_only_default: false,
        aliases: &["grok"],
        is_local: false,
    },
    ProviderCatalogEntry {
        id: "local",
        display_name: "Local OpenAI-Compatible",
        default_base_url: "http://127.0.0.1:1234/v1",
        free_only_default: true,
        aliases: &[],
        is_local: true,
    },
    ProviderCatalogEntry {
        id: "ollama",
        display_name: "Ollama",
        default_base_url: "http://127.0.0.1:11434/v1",
        free_only_default: true,
        aliases: &[],
        is_local: true,
    },
    ProviderCatalogEntry {
        id: "llama-cpp",
        display_name: "llama.cpp Server",
        default_base_url: "http://127.0.0.1:8080/v1",
        free_only_default: true,
        aliases: &["llamacpp"],
        is_local: true,
    },
    ProviderCatalogEntry {
        id: "lmstudio",
        display_name: "LM Studio",
        default_base_url: "http://127.0.0.1:1234/v1",
        free_only_default: true,
        aliases: &["lm-studio"],
        is_local: true,
    },
    ProviderCatalogEntry {
        id: "mlx",
        display_name: "MLX Server (mlx-lm)",
        default_base_url: "http://127.0.0.1:8080/v1",
        free_only_default: true,
        aliases: &["mlx-lm"],
        is_local: true,
    },
];

/// Look up a built-in provider catalog entry by canonical ID or known alias.
pub fn find_supported_provider(id: &str) -> Option<&'static ProviderCatalogEntry> {
    SUPPORTED_PROVIDERS
        .iter()
        .find(|entry| entry.id == id || entry.aliases.contains(&id))
}

/// Default `free_only` setting for a provider ID (derived from `SUPPORTED_PROVIDERS`).
pub fn default_free_only_for_provider(id: &str) -> bool {
    find_supported_provider(id)
        .map(|entry| entry.free_only_default)
        .unwrap_or(true)
}

/// True when `provider_id` is a built-in local provider (or alias) or its
/// configured `base_url` targets loopback (`localhost`, `127.0.0.1`, `::1`).
pub fn is_local_provider(provider_id: &str, base_url: Option<&str>) -> bool {
    if find_supported_provider(provider_id).is_some_and(|entry| entry.is_local) {
        return true;
    }
    base_url
        .and_then(|url| url::Url::parse(url).ok())
        .and_then(|url| url.host_str().map(str::to_string))
        .is_some_and(|host| matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1"))
}

/// Registry of all available provider adapters (lock-free reads via ArcSwap).
pub struct ProviderRegistry {
    providers: arc_swap::ArcSwap<HashMap<String, Arc<dyn ProviderAdapter>>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: arc_swap::ArcSwap::from_pointee(HashMap::new()),
        }
    }

    /// Initialize providers from the application config.
    pub async fn init_from_config(&self, state: &AppState) {
        let config = state.config();
        let mut map = HashMap::with_capacity(config.providers.len());

        for provider_cfg in &config.providers {
            if !provider_cfg.enabled {
                continue;
            }
            if let Some(adapter) = create_adapter(&provider_cfg.id) {
                map.insert(provider_cfg.id.clone(), adapter);
            }
        }
        self.providers.store(Arc::new(map));
    }

    /// Register a single provider adapter.
    pub async fn register(&self, adapter: Arc<dyn ProviderAdapter>) {
        let mut map = (**self.providers.load()).clone();
        map.insert(adapter.provider_id().to_string(), adapter);
        self.providers.store(Arc::new(map));
    }

    /// Get a provider adapter by ID (lock-free).
    pub async fn get(&self, id: &str) -> Option<Arc<dyn ProviderAdapter>> {
        self.providers.load().get(id).cloned()
    }

    /// List all registered provider IDs.
    pub async fn list_ids(&self) -> Vec<String> {
        self.providers.load().keys().cloned().collect()
    }

    /// List all registered provider adapters.
    pub async fn list_all(&self) -> Vec<Arc<dyn ProviderAdapter>> {
        self.providers.load().values().cloned().collect()
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Create a provider adapter instance by ID (or alias).
pub(crate) fn create_adapter(id: &str) -> Option<Arc<dyn ProviderAdapter>> {
    let canonical = find_supported_provider(id).map_or(id, |entry| entry.id);
    match canonical {
        "groq" => Some(Arc::new(crate::providers::groq::GroqAdapter)),
        "google" => Some(Arc::new(crate::providers::google::GoogleAdapter)),
        "openrouter" => Some(Arc::new(crate::providers::stub_adapters::OpenRouterAdapter)),
        "cloudflare" => Some(Arc::new(crate::providers::stub_adapters::CloudflareAdapter)),
        "cerebras" => Some(Arc::new(crate::providers::stub_adapters::CerebrasAdapter)),
        "nvidia" => Some(Arc::new(crate::providers::stub_adapters::NvidiaAdapter)),
        "cohere" => Some(Arc::new(crate::providers::stub_adapters::CohereAdapter)),
        "mistral" => Some(Arc::new(crate::providers::stub_adapters::MistralAdapter)),
        "github-models" => Some(Arc::new(
            crate::providers::stub_adapters::GitHubModelsAdapter,
        )),
        "huggingface" => Some(Arc::new(
            crate::providers::stub_adapters::HuggingFaceAdapter,
        )),
        "zai" => Some(Arc::new(crate::providers::stub_adapters::ZaiAdapter)),
        "siliconflow" => Some(Arc::new(
            crate::providers::stub_adapters::SiliconFlowAdapter,
        )),
        "openai" => Some(Arc::new(crate::providers::openai::OpenAiAdapter)),
        "deepseek" => Some(Arc::new(crate::providers::stub_adapters::DeepSeekAdapter)),
        "xai" => Some(Arc::new(crate::providers::stub_adapters::XaiAdapter)),
        "local" => Some(Arc::new(crate::providers::local::LocalOpenAiAdapter)),
        "ollama" => Some(Arc::new(crate::providers::local::OllamaAdapter)),
        "llama-cpp" => Some(Arc::new(crate::providers::local::LlamaCppAdapter)),
        "lmstudio" => Some(Arc::new(crate::providers::local::LmStudioAdapter)),
        "mlx" => Some(Arc::new(crate::providers::local::MlxAdapter)),
        _ => None,
    }
}

/// Get the provider state as JSON for the admin API.
pub async fn get_providers_state(state: &AppState) -> serde_json::Value {
    let registry = &state.provider_registry;
    let adapters = registry.list_all().await;
    let config = state.config();

    let mut providers = Vec::new();
    for adapter in &adapters {
        let pid = adapter.provider_id();
        let cfg = config.providers.iter().find(|p| p.id == pid);

        let health = state.health_states.get(pid);
        let breaker = state.breaker_states.get(pid);

        providers.push(serde_json::json!({
            "provider_id": pid,
            "display_name": adapter.display_name(),
            "enabled": cfg.map(|c| c.enabled).unwrap_or(false),
            "health_state": health.as_ref().map(|h| format!("{:?}", h.value())).unwrap_or_default(),
            "breaker_state": breaker.as_ref().map(|b| format!("{:?}", b.state())).unwrap_or_default(),
            "supports_chat": adapter.supports_endpoint(&EndpointKind::ChatCompletions),
            "supports_embeddings": adapter.supports_endpoint(&EndpointKind::Embeddings),
        }));
    }

    serde_json::json!({"providers": providers})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_supported_provider_and_alias_resolves_to_matching_adapter() {
        for entry in SUPPORTED_PROVIDERS {
            let adapter = create_adapter(entry.id)
                .unwrap_or_else(|| panic!("missing adapter for {}", entry.id));
            assert_eq!(adapter.provider_id(), entry.id);

            for alias in entry.aliases {
                let aliased = create_adapter(alias)
                    .unwrap_or_else(|| panic!("missing adapter for alias {alias}"));
                assert_eq!(aliased.provider_id(), entry.id);
            }
        }
    }

    #[test]
    fn paid_and_local_provider_metadata_is_consistent() {
        assert!(!default_free_only_for_provider("openai"));
        assert!(!default_free_only_for_provider("deepseek"));
        assert!(!default_free_only_for_provider("xai"));
        assert!(!default_free_only_for_provider("grok"));
        assert!(default_free_only_for_provider("groq"));

        assert!(is_local_provider("mlx", None));
        assert!(is_local_provider("mlx-lm", None));
        assert!(is_local_provider(
            "openai",
            Some("http://127.0.0.1:4000/v1")
        ));
        assert!(!is_local_provider(
            "openai",
            Some("https://api.openai.com/v1")
        ));
        assert!(!is_local_provider("openai", None));
    }
}
