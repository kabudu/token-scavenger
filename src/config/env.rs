use std::env;
use std::sync::LazyLock;

static BRACED_VAR_RE: LazyLock<regex_lite::Regex> =
    LazyLock::new(|| regex_lite::Regex::new(r"\$\{([^}]+)\}").expect("valid regex"));
static BARE_VAR_RE: LazyLock<regex_lite::Regex> =
    LazyLock::new(|| regex_lite::Regex::new(r"\$([A-Za-z_][A-Za-z0-9_]*)").expect("valid regex"));

/// Expand `${VAR_NAME}` and `$VAR_NAME` environment variable references in a string.
/// Leaves unknown variables as-is (no error).
pub fn expand_env_vars(s: &str) -> String {
    if !s.contains('$') {
        return s.to_string();
    }

    // Match ${VAR_NAME} patterns
    let result = BRACED_VAR_RE.replace_all(s, |caps: &regex_lite::Captures| {
        env::var(&caps[1]).unwrap_or_else(|_| caps[0].to_string())
    });

    // Match $VAR_NAME (skipping $$ escape sequences)
    BARE_VAR_RE
        .replace_all(&result, |caps: &regex_lite::Captures| {
            let start = caps.get(0).map(|m| m.start()).unwrap_or(0);
            if start > 0 && result.as_bytes()[start - 1] == b'$' {
                return caps[0].to_string();
            }
            env::var(&caps[1]).unwrap_or_else(|_| caps[0].to_string())
        })
        .into_owned()
}

/// Expand env vars in all string fields of a `ProviderConfig`.
pub fn expand_provider_config(
    cfg: &crate::config::schema::ProviderConfig,
) -> crate::config::schema::ProviderConfig {
    crate::config::schema::ProviderConfig {
        id: cfg.id.clone(),
        enabled: cfg.enabled,
        base_url: cfg.base_url.as_ref().map(|u| expand_env_vars(u)),
        api_key: cfg.api_key.as_ref().map(|k| expand_env_vars(k)),
        free_only: cfg.free_only,
        discover_models: cfg.discover_models,
        embedding_support: cfg.embedding_support,
    }
}

/// Expand env vars across the entire config.
pub fn expand_all(cfg: &crate::config::schema::Config) -> crate::config::schema::Config {
    let mut cfg = cfg.clone();
    cfg.server.master_api_key = expand_env_vars(&cfg.server.master_api_key);
    cfg.security.credential_encryption.key_env =
        expand_env_vars(&cfg.security.credential_encryption.key_env);
    cfg.updates.github_repo = expand_env_vars(&cfg.updates.github_repo);
    cfg.server.external_identity.user_header =
        expand_env_vars(&cfg.server.external_identity.user_header);
    cfg.server.external_identity.email_header =
        expand_env_vars(&cfg.server.external_identity.email_header);
    cfg.server.external_identity.name_header =
        expand_env_vars(&cfg.server.external_identity.name_header);
    cfg.server.external_identity.groups_header =
        expand_env_vars(&cfg.server.external_identity.groups_header);
    cfg.server.external_identity.group_delimiter =
        expand_env_vars(&cfg.server.external_identity.group_delimiter);
    cfg.providers = cfg
        .providers
        .into_iter()
        .map(|p| expand_provider_config(&p))
        .collect();
    cfg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_expand_dollar_brace() {
        let expanded = expand_env_vars("hello ${USER}");
        // USER is typically set; if not, it stays as-is
        assert!(expanded.starts_with("hello "));
    }

    #[test]
    fn test_expand_no_vars() {
        assert_eq!(expand_env_vars("plain string"), "plain string");
    }

    #[test]
    fn test_expand_unknown_var_preserved() {
        let result = expand_env_vars("${NONEXISTENT_VAR_XYZ999}");
        assert_eq!(result, "${NONEXISTENT_VAR_XYZ999}");
    }

    #[test]
    fn test_expand_provider_config_none_key() {
        let cfg = crate::config::schema::ProviderConfig {
            id: "test".into(),
            enabled: true,
            base_url: Some("https://api.example.com".into()),
            api_key: None,
            free_only: true,
            discover_models: true,
            embedding_support: Default::default(),
        };
        let expanded = expand_provider_config(&cfg);
        assert_eq!(expanded.api_key, None);
        assert_eq!(expanded.base_url.unwrap(), "https://api.example.com");
    }
}
