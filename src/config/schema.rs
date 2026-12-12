use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Top-level application configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Configuration version for schema migration compatibility.
    #[serde(default = "default_config_version")]
    pub version: String,
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub database: DatabaseConfig,
    #[serde(default)]
    pub logging: LoggingConfig,
    #[serde(default)]
    pub metrics: MetricsConfig,
    #[serde(default)]
    pub security: SecurityConfig,
    #[serde(default)]
    pub retention: RetentionConfig,
    #[serde(default)]
    pub updates: UpdateConfig,
    #[serde(default)]
    pub routing: RoutingConfig,
    #[serde(default)]
    pub resilience: ResilienceConfig,
    #[serde(default)]
    pub providers: Vec<ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecurityConfig {
    #[serde(default)]
    pub credential_encryption: CredentialEncryptionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialEncryptionConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_credential_key_env")]
    pub key_env: String,
}

impl Default for CredentialEncryptionConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            key_env: default_credential_key_env(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionConfig {
    #[serde(default = "default_usage_retention_days")]
    pub usage_days: u32,
    #[serde(default = "default_health_retention_days")]
    pub health_event_days: u32,
    #[serde(default = "default_audit_retention_days")]
    pub audit_days: u32,
    #[serde(default = "default_trace_retention_days")]
    pub request_trace_days: u32,
}

impl Default for RetentionConfig {
    fn default() -> Self {
        Self {
            usage_days: default_usage_retention_days(),
            health_event_days: default_health_retention_days(),
            audit_days: default_audit_retention_days(),
            request_trace_days: default_trace_retention_days(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_update_repo")]
    pub github_repo: String,
    #[serde(default = "default_update_check_interval_secs")]
    pub check_interval_secs: u64,
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            github_repo: default_update_repo(),
            check_interval_secs: default_update_check_interval_secs(),
        }
    }
}

/// HTTP server binding and auth settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default = "default_bind")]
    pub bind: String,
    #[serde(default)]
    pub master_api_key: String,
    #[serde(default)]
    pub external_identity: ExternalIdentityConfig,
    #[serde(default)]
    pub allowed_cors_origins: Vec<String>,
    #[serde(default)]
    pub allow_query_api_keys: bool,
    #[serde(default)]
    pub ui_session_auth: bool,
    #[serde(default = "default_true")]
    pub ui_enabled: bool,
    #[serde(default = "default_ui_path")]
    pub ui_path: String,
    #[serde(default = "default_request_timeout_ms")]
    pub request_timeout_ms: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind: default_bind(),
            master_api_key: String::new(),
            external_identity: ExternalIdentityConfig::default(),
            allowed_cors_origins: Vec::new(),
            allow_query_api_keys: false,
            ui_session_auth: false,
            ui_enabled: true,
            ui_path: default_ui_path(),
            request_timeout_ms: default_request_timeout_ms(),
        }
    }
}

/// Trusted reverse-proxy identity headers for admin UI/API access.
///
/// TokenScavenger does not perform the OAuth/OIDC browser dance itself. Instead,
/// an operator can place it behind an identity-aware proxy such as oauth2-proxy,
/// Dex, Authelia, Keycloak, Zitadel, or a cloud load balancer that authenticates
/// Google, GitHub, Microsoft, or another OIDC provider and forwards identity
/// headers to TokenScavenger.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalIdentityConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_external_user_header")]
    pub user_header: String,
    #[serde(default = "default_external_email_header")]
    pub email_header: String,
    #[serde(default = "default_external_name_header")]
    pub name_header: String,
    #[serde(default = "default_external_groups_header")]
    pub groups_header: String,
    #[serde(default = "default_external_group_delimiter")]
    pub group_delimiter: String,
    #[serde(default)]
    pub read_only_groups: Vec<String>,
    #[serde(default)]
    pub operator_groups: Vec<String>,
    #[serde(default)]
    pub config_editor_groups: Vec<String>,
    #[serde(default)]
    pub credential_manager_groups: Vec<String>,
    #[serde(default)]
    pub admin_groups: Vec<String>,
}

impl Default for ExternalIdentityConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            user_header: default_external_user_header(),
            email_header: default_external_email_header(),
            name_header: default_external_name_header(),
            groups_header: default_external_groups_header(),
            group_delimiter: default_external_group_delimiter(),
            read_only_groups: Vec::new(),
            operator_groups: Vec::new(),
            config_editor_groups: Vec::new(),
            credential_manager_groups: Vec::new(),
            admin_groups: Vec::new(),
        }
    }
}

/// SQLite database configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    #[serde(default = "default_db_path")]
    pub path: String,
    #[serde(default = "default_db_max_connections")]
    pub max_connections: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            path: default_db_path(),
            max_connections: default_db_max_connections(),
        }
    }
}

/// Structured logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_format")]
    pub format: String,
    #[serde(default = "default_log_level")]
    pub level: String,
    /// Optional log path. Relative paths are resolved from the process working directory.
    /// When omitted, logs are written beside the SQLite database.
    #[serde(default)]
    pub file_path: Option<String>,
    #[serde(default = "default_log_max_files")]
    pub max_files: usize,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            format: default_log_format(),
            level: default_log_level(),
            file_path: None,
            max_files: default_log_max_files(),
        }
    }
}

/// Prometheus metrics configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_metrics_path")]
    pub path: String,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            path: default_metrics_path(),
        }
    }
}

/// Routing policy configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingConfig {
    #[serde(default = "default_true")]
    pub free_first: bool,
    #[serde(default)]
    pub allow_paid_fallback: bool,
    #[serde(default)]
    pub objective: RoutingObjective,
    #[serde(default)]
    pub model_group_objectives: HashMap<String, RoutingObjective>,
    #[serde(default)]
    pub budgets: RoutingBudgetConfig,
    #[serde(
        default = "default_model_group_strategy",
        alias = "default_alias_strategy"
    )]
    pub default_model_group_strategy: String,
    #[serde(default)]
    pub provider_order: Vec<String>,
    /// First meaningful streaming-content timeout overrides in milliseconds.
    /// Keys may be a requested model/group, `provider/model`, or upstream model ID.
    #[serde(default = "default_stream_first_content_timeout_ms")]
    pub stream_first_content_timeout_ms: HashMap<String, u64>,
    /// Retry an upstream stream that ends before meaningful content as one
    /// non-streaming request to the same provider/model. The recovered response
    /// is translated back into OpenAI-compatible SSE events.
    #[serde(default)]
    pub recover_empty_stream_with_non_streaming: bool,
    /// Opt-in subtask tiers, rules, and scoped conversation affinity.
    /// Disabled by default; literal models keep their current route.
    #[serde(default)]
    pub agent: AgentRoutingConfig,
    #[serde(default)]
    pub extraction: ExtractionConfig,
}

impl Default for RoutingConfig {
    fn default() -> Self {
        Self {
            free_first: true,
            allow_paid_fallback: false,
            objective: RoutingObjective::default(),
            model_group_objectives: HashMap::new(),
            budgets: RoutingBudgetConfig::default(),
            default_model_group_strategy: default_model_group_strategy(),
            provider_order: Vec::new(),
            stream_first_content_timeout_ms: default_stream_first_content_timeout_ms(),
            recover_empty_stream_with_non_streaming: false,
            agent: AgentRoutingConfig::default(),
            extraction: ExtractionConfig::default(),
        }
    }
}

/// Explicit project and ordinary model-group bindings for local extraction.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ExtractionConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub routes: HashMap<String, ExtractionRouteConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtractionRouteConfig {
    pub project_ids: Vec<String>,
    pub recipe: crate::router::extraction::ReviewedRecipe,
}

/// Opt-in subtask routing. `enabled = false` preserves existing route semantics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRoutingConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub mode: AgentRoutingMode,
    #[serde(default = "default_session_idle_ttl")]
    pub session_idle_ttl_seconds: u64,
    #[serde(default = "default_session_max_lifetime")]
    pub session_max_lifetime_seconds: u64,
    #[serde(default = "default_max_sessions")]
    pub max_sessions: usize,
    #[serde(default = "default_max_sessions_per_project")]
    pub max_sessions_per_project: usize,
    #[serde(default = "default_max_agent_candidates")]
    pub max_candidates: usize,
    #[serde(default)]
    pub profiles: HashMap<String, AgentProfileConfig>,
    #[serde(default)]
    pub rules: Vec<AgentRuleConfig>,
    #[serde(default)]
    pub classifier: AgentClassifierConfig,
}

impl Default for AgentRoutingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: AgentRoutingMode::Rules,
            session_idle_ttl_seconds: default_session_idle_ttl(),
            session_max_lifetime_seconds: default_session_max_lifetime(),
            max_sessions: default_max_sessions(),
            max_sessions_per_project: default_max_sessions_per_project(),
            max_candidates: default_max_agent_candidates(),
            profiles: HashMap::new(),
            rules: Vec::new(),
            classifier: AgentClassifierConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AgentRoutingMode {
    #[default]
    Rules,
    Shadow,
    Adaptive,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentTier {
    Economy,
    Standard,
    Advanced,
}

impl AgentTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Economy => "economy",
            Self::Standard => "standard",
            Self::Advanced => "advanced",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "economy" => Some(Self::Economy),
            "standard" => Some(Self::Standard),
            "advanced" => Some(Self::Advanced),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AffinityMode {
    Off,
    #[default]
    Prefer,
    Required,
}

impl AffinityMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Prefer => "prefer",
            Self::Required => "required",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "off" => Some(Self::Off),
            "prefer" => Some(Self::Prefer),
            "required" => Some(Self::Required),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentProfileConfig {
    pub default_tier: AgentTier,
    pub economy_group: String,
    pub standard_group: String,
    pub advanced_group: String,
    #[serde(default)]
    pub affinity: AffinityMode,
}

impl AgentProfileConfig {
    pub fn group_for(&self, tier: AgentTier) -> &str {
        match tier {
            AgentTier::Economy => &self.economy_group,
            AgentTier::Standard => &self.standard_group,
            AgentTier::Advanced => &self.advanced_group,
        }
    }

    pub fn groups(&self) -> [&str; 3] {
        [
            self.economy_group.as_str(),
            self.standard_group.as_str(),
            self.advanced_group.as_str(),
        ]
    }
}

/// Ordered operator rule. The first matching rule for a profile wins.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRuleConfig {
    pub profile: String,
    #[serde(default)]
    pub task_type: Option<String>,
    #[serde(default)]
    pub phase: Option<String>,
    #[serde(default)]
    pub tools_required: Option<bool>,
    #[serde(default)]
    pub json_required: Option<bool>,
    #[serde(default)]
    pub vision_required: Option<bool>,
    #[serde(default)]
    pub min_input_bytes: Option<u64>,
    #[serde(default)]
    pub max_input_bytes: Option<u64>,
    pub tier: AgentTier,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ClassifierScope {
    #[default]
    SubtaskBoundary,
    PerRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentClassifierConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub provider_id: String,
    #[serde(default)]
    pub model_id: String,
    #[serde(default)]
    pub include_task_excerpt: bool,
    #[serde(default)]
    pub scope: ClassifierScope,
    #[serde(default = "default_classifier_confidence")]
    pub confidence_threshold: f64,
    #[serde(default = "default_classifier_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default = "default_classifier_input_bytes")]
    pub max_input_bytes: usize,
    #[serde(default = "default_classifier_output_tokens")]
    pub max_output_tokens: u32,
    #[serde(default = "default_classifier_concurrency")]
    pub max_concurrency: usize,
    #[serde(default = "default_classifier_concurrency_per_project")]
    pub max_concurrency_per_project: usize,
    #[serde(default = "default_classifier_cache_capacity")]
    pub cache_capacity: u64,
    #[serde(default = "default_classifier_cache_ttl")]
    pub cache_ttl_seconds: u64,
    /// Fraction of unresolved shadow/adaptive decisions that may call the classifier.
    #[serde(default = "default_classifier_sample_rate")]
    pub sample_rate: f64,
    /// Projects allowed to send text to the configured classifier.
    /// Empty means no project, including the default project, may classify.
    #[serde(default)]
    pub allowed_project_ids: Vec<String>,
}

impl Default for AgentClassifierConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            provider_id: String::new(),
            model_id: String::new(),
            include_task_excerpt: false,
            scope: ClassifierScope::SubtaskBoundary,
            confidence_threshold: default_classifier_confidence(),
            timeout_ms: default_classifier_timeout_ms(),
            max_input_bytes: default_classifier_input_bytes(),
            max_output_tokens: default_classifier_output_tokens(),
            max_concurrency: default_classifier_concurrency(),
            max_concurrency_per_project: default_classifier_concurrency_per_project(),
            cache_capacity: default_classifier_cache_capacity(),
            cache_ttl_seconds: default_classifier_cache_ttl(),
            sample_rate: default_classifier_sample_rate(),
            allowed_project_ids: Vec::new(),
        }
    }
}

/// Policy objective used to score otherwise eligible provider/model attempts.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RoutingObjective {
    MinCost,
    MinLatency,
    #[default]
    Balanced,
    QualityFirst,
    LocalOnly,
}

/// Hard budget limits. All values are USD.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RoutingBudgetConfig {
    #[serde(default)]
    pub max_cost_per_request_usd: Option<f64>,
    #[serde(default)]
    pub max_cost_per_day_usd: Option<f64>,
    #[serde(default)]
    pub max_cost_per_provider_per_day_usd: HashMap<String, f64>,
    #[serde(default)]
    pub max_cost_per_model_group_per_day_usd: HashMap<String, f64>,
}

/// Resilience and circuit-breaker settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResilienceConfig {
    #[serde(default = "default_max_retries")]
    pub max_retries_per_provider: u32,
    #[serde(default = "default_breaker_threshold")]
    pub breaker_failure_threshold: u32,
    #[serde(default = "default_breaker_cooldown_secs")]
    pub breaker_cooldown_secs: u64,
    #[serde(default = "default_health_probe_interval")]
    pub health_probe_interval_secs: u64,
}

impl Default for ResilienceConfig {
    fn default() -> Self {
        Self {
            max_retries_per_provider: default_max_retries(),
            breaker_failure_threshold: default_breaker_threshold(),
            breaker_cooldown_secs: default_breaker_cooldown_secs(),
            health_probe_interval_secs: default_health_probe_interval(),
        }
    }
}

/// A single upstream provider configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderConfig {
    pub id: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    #[serde(default = "default_true")]
    pub free_only: bool,
    #[serde(default = "default_true")]
    pub discover_models: bool,
    #[serde(default)]
    pub embedding_support: ProviderEmbeddingSupport,
}

/// How OpenAI-compatible local adapters should advertise embeddings support.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderEmbeddingSupport {
    /// Probe `/embeddings` during discovery before marking a local model as embedding-capable.
    #[default]
    Auto,
    /// Mark discovered models as embedding-capable without probing.
    Enabled,
    /// Do not advertise embeddings support for discovered local models.
    Disabled,
}

// Default values
fn default_config_version() -> String {
    "0.1.0".to_string()
}
fn default_bind() -> String {
    "0.0.0.0:8000".to_string()
}
fn default_true() -> bool {
    true
}
fn default_ui_path() -> String {
    "/ui".to_string()
}
fn default_request_timeout_ms() -> u64 {
    120_000
}
fn default_log_max_files() -> usize {
    7
}
fn default_session_idle_ttl() -> u64 {
    600
}
fn default_session_max_lifetime() -> u64 {
    3600
}
fn default_max_sessions() -> usize {
    10_000
}
fn default_max_sessions_per_project() -> usize {
    1_000
}
fn default_max_agent_candidates() -> usize {
    256
}
fn default_classifier_confidence() -> f64 {
    0.8
}
fn default_classifier_timeout_ms() -> u64 {
    300
}
fn default_classifier_input_bytes() -> usize {
    8192
}
fn default_classifier_output_tokens() -> u32 {
    128
}
fn default_classifier_concurrency() -> usize {
    32
}
fn default_classifier_concurrency_per_project() -> usize {
    4
}
fn default_classifier_cache_capacity() -> u64 {
    10_000
}
fn default_classifier_cache_ttl() -> u64 {
    300
}
fn default_classifier_sample_rate() -> f64 {
    1.0
}
fn default_stream_first_content_timeout_ms() -> HashMap<String, u64> {
    HashMap::from([
        ("preview:ox-alpha".to_string(), 180_000),
        ("preview:union-alpha".to_string(), 180_000),
    ])
}
fn default_credential_key_env() -> String {
    "TOKENSCAVENGER_CREDENTIAL_KEY".to_string()
}
fn default_usage_retention_days() -> u32 {
    30
}
fn default_health_retention_days() -> u32 {
    30
}
fn default_audit_retention_days() -> u32 {
    90
}
fn default_trace_retention_days() -> u32 {
    30
}
fn default_update_repo() -> String {
    "kabudu/token-scavenger".to_string()
}
fn default_update_check_interval_secs() -> u64 {
    21_600
}
fn default_external_user_header() -> String {
    "x-auth-request-user".to_string()
}
fn default_external_email_header() -> String {
    "x-auth-request-email".to_string()
}
fn default_external_name_header() -> String {
    "x-auth-request-preferred-username".to_string()
}
fn default_external_groups_header() -> String {
    "x-auth-request-groups".to_string()
}
fn default_external_group_delimiter() -> String {
    ",".to_string()
}
fn default_db_path() -> String {
    "tokenscavenger.db".to_string()
}
fn default_db_max_connections() -> u32 {
    8
}
fn default_log_format() -> String {
    "json".to_string()
}
fn default_log_level() -> String {
    "info".to_string()
}
fn default_metrics_path() -> String {
    "/metrics".to_string()
}
fn default_model_group_strategy() -> String {
    "provider-priority".to_string()
}
fn default_max_retries() -> u32 {
    2
}
fn default_breaker_threshold() -> u32 {
    3
}
fn default_breaker_cooldown_secs() -> u64 {
    60
}
fn default_health_probe_interval() -> u64 {
    30
}
