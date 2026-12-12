//! Bounded, deterministic extraction for a versioned text template.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;

pub const MAX_INPUT_BYTES: usize = 32 * 1024;
pub const MAX_RECIPE_BYTES: usize = 16 * 1024;
pub(super) const MAX_LINES: usize = 32;
const MAX_MARKER_BYTES: usize = 256;
const MAX_VALUE_BYTES: usize = 512;
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Validator {
    #[default]
    Text,
    Date,
    Digits,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Line {
    Exact {
        text: String,
    },
    Capture {
        field: String,
        #[serde(default)]
        validator: Validator,
        prefix: String,
        #[serde(default)]
        suffix: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Recipe {
    version: u8,
    instruction: String,
    lines: Vec<Line>,
}

/// A reviewed recipe embedded in configuration. Deserialize and verify once per
/// configuration snapshot. Only the source and its digest are serialized.
#[derive(Clone, Serialize)]
pub struct ReviewedRecipe {
    json: String,
    sha256: String,
    #[serde(skip)]
    compiled: Arc<CompiledRecipe>,
}

impl std::fmt::Debug for ReviewedRecipe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReviewedRecipe")
            .field("sha256", &self.sha256)
            .finish_non_exhaustive()
    }
}

impl<'de> Deserialize<'de> for ReviewedRecipe {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            json: String,
            sha256: String,
        }

        let Wire { json, sha256 } = Wire::deserialize(deserializer)?;
        let compiled =
            CompiledRecipe::compile(json.as_bytes()).map_err(serde::de::Error::custom)?;
        if format!("{:x}", Sha256::digest(json.as_bytes())) != sha256 {
            return Err(serde::de::Error::custom("reviewed recipe SHA-256 mismatch"));
        }
        Ok(Self {
            json,
            sha256,
            compiled: Arc::new(compiled),
        })
    }
}

impl ReviewedRecipe {
    pub fn revision(&self) -> &str {
        &self.sha256
    }

    pub fn evaluate<'input>(&self, input: &'input str) -> Result<Extraction<'input>, Abstention> {
        self.compiled.evaluate(input)
    }
}

/// Validated, immutable recipe. Every line must match in order, through EOF.
pub struct CompiledRecipe {
    instruction: String,
    lines: Vec<Line>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeError {
    Size,
    Syntax,
    Version,
    Shape,
    Marker,
}

impl std::fmt::Display for RecipeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Size => "recipe exceeds its byte limit",
            Self::Syntax => "recipe does not match the versioned JSON schema",
            Self::Version => "unsupported recipe version",
            Self::Shape => "recipe requires a template marker and exactly one capture per field",
            Self::Marker => "recipe has an invalid or overlapping line marker",
        })
    }
}

impl std::error::Error for RecipeError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Abstention {
    InputSize,
    TemplateMismatch,
    InvalidField,
}

impl Abstention {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::InputSize => "input_limit",
            Self::TemplateMismatch => "template_mismatch",
            Self::InvalidField => "invalid_field",
        }
    }
}

pub type Extraction<'a> = std::collections::BTreeMap<String, &'a str>;

impl CompiledRecipe {
    pub fn compile(bytes: &[u8]) -> Result<Self, RecipeError> {
        if bytes.len() > MAX_RECIPE_BYTES {
            return Err(RecipeError::Size);
        }
        // Keep parser diagnostics private because the artifact is untrusted.
        let recipe: Recipe = serde_json::from_slice(bytes).map_err(|_| RecipeError::Syntax)?;
        if recipe.version != 1 {
            return Err(RecipeError::Version);
        }
        if recipe.instruction.trim().is_empty()
            || recipe.instruction.len() > 4096
            || recipe.lines.len() > MAX_LINES
        {
            return Err(RecipeError::Shape);
        }

        // A fixed, nonempty first line serves as an explicit template marker.
        if !matches!(
            recipe.lines.first(),
            Some(Line::Exact { text }) if !text.trim().is_empty()
        ) {
            return Err(RecipeError::Shape);
        }
        let mut fields = std::collections::BTreeSet::new();
        let mut prefixes: Vec<&str> = Vec::new();
        for line in &recipe.lines {
            match line {
                Line::Exact { text } if !valid_marker(text) => return Err(RecipeError::Marker),
                Line::Exact { .. } => {}
                Line::Capture {
                    field,
                    validator: _,
                    prefix,
                    suffix,
                } => {
                    if field.is_empty()
                        || field.len() > 64
                        || !field
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                        || !fields.insert(field)
                    {
                        return Err(RecipeError::Shape);
                    }
                    if prefix.trim().is_empty()
                        || !valid_marker(prefix)
                        || !valid_marker(suffix)
                        || prefixes
                            .iter()
                            .any(|prior| prior.starts_with(prefix) || prefix.starts_with(prior))
                    {
                        return Err(RecipeError::Marker);
                    }

                    prefixes.push(prefix);
                }
            }
        }
        if fields.is_empty() {
            return Err(RecipeError::Shape);
        }
        // Literal boilerplate cannot masquerade as a captured field.
        if recipe.lines.iter().any(|line| {
            matches!(line, Line::Exact { text } if prefixes.iter().any(|p| text.starts_with(p)))
        }) {
            return Err(RecipeError::Marker);
        }
        Ok(Self {
            instruction: recipe.instruction,
            lines: recipe.lines,
        })
    }

    pub fn evaluate<'input>(&self, input: &'input str) -> Result<Extraction<'input>, Abstention> {
        if input.len() > MAX_INPUT_BYTES {
            return Err(Abstention::InputSize);
        }
        let mut input_lines = input.lines();
        let mut values = Extraction::new();
        for op in &self.lines {
            let line = input_lines.next().ok_or(Abstention::TemplateMismatch)?;
            match op {
                Line::Exact { text } if line != text => return Err(Abstention::TemplateMismatch),
                Line::Exact { .. } => {}
                Line::Capture {
                    field,
                    validator,
                    prefix,
                    suffix,
                } => {
                    let value = line
                        .strip_prefix(prefix)
                        .and_then(|line| line.strip_suffix(suffix))
                        .ok_or(Abstention::TemplateMismatch)?
                        .trim_matches(' ');
                    if !valid_value(*validator, value) {
                        return Err(Abstention::InvalidField);
                    }
                    values.insert(field.clone(), value);
                }
            }
        }
        if input_lines.next().is_some() {
            return Err(Abstention::TemplateMismatch);
        }
        if serde_json::to_vec(&values)
            .map_err(|_| Abstention::InvalidField)?
            .len()
            > 4096
        {
            return Err(Abstention::InputSize);
        }
        Ok(values)
    }
}

fn valid_marker(value: &str) -> bool {
    value.len() <= MAX_MARKER_BYTES && !value.chars().any(char::is_control)
}

fn valid_value(field: Validator, value: &str) -> bool {
    match field {
        Validator::Text => {
            value.len() <= MAX_VALUE_BYTES
                && !value.trim().is_empty()
                && !value.chars().any(char::is_control)
        }
        Validator::Digits => {
            !value.is_empty()
                && value.len() <= MAX_VALUE_BYTES
                && value.bytes().all(|b| b.is_ascii_digit())
        }
        Validator::Date => {
            let bytes = value.as_bytes();
            bytes.len() == 10
                && bytes.iter().enumerate().all(|(i, b)| {
                    if matches!(i, 4 | 7) {
                        *b == b'-'
                    } else {
                        b.is_ascii_digit()
                    }
                })
                && !value.starts_with("0000")
                && NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
        }
    }
}

pub(crate) fn wire_eligible(req: &crate::api::openai::chat::ChatRequest) -> bool {
    let [system, user] = req.messages.values.as_slice() else {
        return false;
    };
    req.stream != Some(true)
        && req.extra.is_empty()
        && !req.messages.has_extensions
        && req.temperature.is_none_or(|value| value == 0.0)
        && req.top_p.is_none()
        && req.max_tokens.is_none()
        && req.stop.is_none()
        && req.presence_penalty.is_none()
        && req.frequency_penalty.is_none()
        && req.user.is_none()
        && req.tools.is_none()
        && req.tool_choice.is_none()
        && req.response_format.as_ref().is_some_and(|format| {
            !format.has_extensions
                && format.value.format_type == "json_object"
                && format.value.json_schema.is_none()
        })
        && req.messages.values.iter().all(|message| {
            message.name.is_none() && message.tool_calls.is_none() && message.tool_call_id.is_none()
        })
        && system.role == "system"
        && system
            .content
            .as_ref()
            .and_then(serde_json::Value::as_str)
            .is_some()
        && user.role == "user"
        && user
            .content
            .as_ref()
            .is_some_and(serde_json::Value::is_string)
}

pub(crate) async fn try_chat(
    state: &crate::app::state::AppState,
    request: &crate::api::openai::chat::NormalizedChatRequest,
    context: &crate::router::context::RoutingContext,
) -> Result<Option<crate::api::openai::chat::ChatResponse>, crate::api::error::ApiError> {
    use crate::api::error::ApiError;
    use crate::api::openai::chat::{ChatChoice, ChatResponse, ChatResponseMessage, UsageResponse};
    let config = state.config();
    if !config.routing.extraction.enabled || !context.project.enforce_policy {
        return Ok(None);
    }
    let Some(route) = config.routing.extraction.routes.get(&request.model) else {
        return Ok(None);
    };
    if request
        .messages
        .first()
        .and_then(|m| m.content.as_ref())
        .and_then(serde_json::Value::as_str)
        != Some(route.recipe.compiled.instruction.as_str())
        || config.routing.agent.profiles.contains_key(&request.model)
        || !route.project_ids.contains(&context.project.project_id)
    {
        return Ok(None);
    }
    // An enabled persisted group is the policy boundary. A raw upstream alias
    // or a group that has been deleted/disabled cannot trigger extraction.
    if super::model_groups::resolve_model_group_targets(state, &request.model)
        .await
        .is_none()
    {
        return Ok(None);
    }
    let denied =
        crate::projects::compiled_policy_skip_reasons(state, &context.project, &request.model)
            .await?;
    if !denied.is_empty() {
        let reason = if denied
            .iter()
            .any(|reason| reason == "project_policy_denied")
        {
            "policy_denied"
        } else {
            "request_limited"
        };
        record_denial(state, context, route.recipe.revision(), reason).await;
        return Err(if reason == "policy_denied" {
            ApiError::Forbidden
        } else {
            ApiError::RateLimited {
                message: "Extraction request exceeds project or key limits".into(),
                retry_after: None,
            }
        });
    }
    let started = std::time::Instant::now();
    let input = request
        .messages
        .get(1)
        .and_then(|message| message.content.as_ref())
        .and_then(serde_json::Value::as_str);
    let result = input
        .ok_or(Abstention::TemplateMismatch)
        .and_then(|text| route.recipe.evaluate(text));
    let eval_ms = started.elapsed().as_millis() as i64;
    let revision = route.recipe.revision();
    let id = &context.public_request_id;
    let record = match result {
        Ok(record) => record,
        Err(reason) => {
            crate::metrics::prometheus::record_extraction_decision(reason.as_str());
            crate::observability::record_event(
                state,
                crate::observability::TraceEventRecord {
                    request_id: id,
                    event_type: "extraction_decision",
                    provider_id: None,
                    model_id: None,
                    outcome: Some("abstention"),
                    latency_ms: Some(eval_ms),
                    details: serde_json::json!({
                        "revision": revision,
                        "reason": reason.as_str(),
                    }),
                },
            )
            .await;
            return Ok(None);
        }
    };
    let content = serde_json::to_string(&record)
        .map_err(|_| ApiError::InternalError("Could not serialize extraction".into()))?;
    if content.len() > 4096 {
        return Ok(None);
    }
    let admitted = crate::usage::accounting::record_compiled_extraction(
        state,
        context,
        &request.model,
        revision,
        eval_ms,
    )
    .await
    .map_err(|error| {
        tracing::warn!(error = %error, "Could not account for extraction");
        ApiError::InternalError("Could not account for extraction".into())
    })?;
    use crate::usage::accounting::CompiledAdmission;
    match admitted {
        CompiledAdmission::Admitted => {}
        CompiledAdmission::Forbidden => {
            record_denial(state, context, revision, "policy_denied").await;
            return Err(ApiError::Forbidden);
        }
        CompiledAdmission::GroupUnavailable => return Ok(None),
        CompiledAdmission::RateLimited => {
            record_denial(state, context, revision, "request_limited").await;
            return Err(ApiError::RateLimited {
                message: "Extraction request could not be admitted".into(),
                retry_after: None,
            });
        }
    }
    crate::metrics::prometheus::record_project_usage(
        &context.project.project_id,
        "chat",
        "success",
        0,
        0,
        0.0,
    );
    crate::metrics::prometheus::record_extraction_decision("hit");
    Ok(Some(ChatResponse {
        id: id.clone(),
        object: "chat.completion".into(),
        created: chrono::Utc::now().timestamp(),
        model: request.model.clone(),
        choices: vec![ChatChoice {
            index: 0,
            message: ChatResponseMessage {
                role: "assistant".into(),
                content: Some(content),
                tool_calls: None,
            },
            finish_reason: Some("stop".into()),
            logprobs: None,
        }],
        usage: Some(UsageResponse {
            prompt_tokens: 0,
            completion_tokens: 0,
            total_tokens: 0,
            prompt_cache_hit_tokens: None,
            prompt_cache_miss_tokens: None,
            reasoning_tokens: None,
        }),
    }))
}

async fn record_denial(
    state: &crate::app::state::AppState,
    context: &crate::router::context::RoutingContext,
    revision: &str,
    reason: &'static str,
) {
    crate::metrics::prometheus::record_extraction_decision(reason);
    crate::observability::record_event(
        state,
        crate::observability::TraceEventRecord {
            request_id: &context.public_request_id,
            event_type: "extraction_decision",
            provider_id: None,
            model_id: None,
            outcome: Some("denied"),
            latency_ms: None,
            details: serde_json::json!({"revision": revision, "reason": reason}),
        },
    )
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXTRACT_INSTRUCTION: &str = "Extract ticket fields";
    const RECIPE: &str = r#"{"version":1,"instruction":"Extract ticket fields","lines":[
        {"op":"exact","text":"Ticket Alert v1"},
        {"op":"capture","field":"title","prefix":"Title: "},
        {"op":"capture","field":"count","validator":"digits","prefix":"Count: "},
        {"op":"capture","field":"due","validator":"date","prefix":"Due: "}
    ]}"#;
    const ALERT: &str = "Ticket Alert v1\nTitle: Résultats α\nCount: 12345\nDue: 2024-02-29";

    #[test]
    fn unknown_nested_options_abstain_before_normalization() {
        let wire = serde_json::json!({
            "model": "ticket-extract-v1",
            "messages": [
                {"role":"system","content":EXTRACT_INSTRUCTION},
                {"role":"user","content":ALERT}
            ],
            "response_format": {"type":"json_object"}
        });
        let convert =
            |body| serde_json::from_value::<crate::api::openai::chat::ChatRequest>(body).unwrap();
        assert!(wire_eligible(&convert(wire.clone())));
        let mut extended_message = wire.clone();
        extended_message["messages"][1]["refusal"] = serde_json::Value::Null;
        assert!(!wire_eligible(&convert(extended_message)));
        let mut extended_format = wire;
        extended_format["response_format"]["extension"] = serde_json::Value::Null;
        assert!(!wire_eligible(&convert(extended_format)));
    }

    #[test]
    fn extracts_only_values_in_the_document() {
        let recipe = CompiledRecipe::compile(RECIPE.as_bytes()).unwrap();
        let expected = Extraction::from([
            ("title".into(), "Résultats α"),
            ("count".into(), "12345"),
            ("due".into(), "2024-02-29"),
        ]);
        assert_eq!(recipe.evaluate(ALERT), Ok(expected));
        let windows = ALERT.replace('\n', "\r\n");
        assert_eq!(recipe.evaluate(&windows), recipe.evaluate(ALERT));
        for suffix in ["", "a", "é", "🦀", " 結果"] {
            let title = format!("Résultats α{suffix}");
            let text = ALERT.replace("Résultats α", &title);
            assert_eq!(recipe.evaluate(&text).unwrap()["title"], title);
        }
    }

    #[test]
    fn abstains_on_layout_drift_conflicts_and_invalid_fields() {
        let recipe = CompiledRecipe::compile(RECIPE.as_bytes()).unwrap();
        for drift in [
            ALERT.replace("Alert v1", "Alert v2"),
            ALERT.replace("Title: ", "Headline: "),
            format!("{ALERT}\nCount: 99999"),
            ALERT.replace("Résultats α", "first\nTitle: second"),
        ] {
            assert_eq!(recipe.evaluate(&drift), Err(Abstention::TemplateMismatch));
        }
        for bad in [
            ALERT.replace("2024-02-29", "2023-02-29"),
            ALERT.replace("2024-02-29", "2024-2-29"),
            ALERT.replace("12345", "https://elsewhere.test"),
            ALERT.replace("Résultats α", "\u{0000}"),
        ] {
            assert_eq!(recipe.evaluate(&bad), Err(Abstention::InvalidField));
        }
        assert_eq!(
            recipe.evaluate(&"a".repeat(MAX_INPUT_BYTES + 1)),
            Err(Abstention::InputSize)
        );
    }

    #[test]
    fn mutated_alerts_never_invent_fields_or_change_verdict_on_repeat() {
        let recipe = CompiledRecipe::compile(RECIPE.as_bytes()).unwrap();
        for (index, _) in ALERT
            .char_indices()
            .chain(std::iter::once((ALERT.len(), ' ')))
        {
            for insertion in ["é", "🦀", "\n", "\r", "\u{0000}", " "] {
                let mut alert = ALERT.to_owned();
                alert.insert_str(index, insertion);
                let first = recipe.evaluate(&alert);
                assert_eq!(first, recipe.evaluate(&alert));
                if let Ok(value) = first {
                    for field in value.values() {
                        assert!(alert.contains(*field));
                    }
                    assert!(NaiveDate::parse_from_str(value["due"], "%Y-%m-%d").is_ok());
                }
            }
        }
    }

    #[test]
    fn rejects_malformed_or_ambiguous_recipes() {
        for (bad, expected) in [
            (
                RECIPE.replace("\"version\":1", "\"version\":2"),
                RecipeError::Version,
            ),
            (
                RECIPE.replace("\"version\":1", "\"version\":1,\"extra\":1"),
                RecipeError::Syntax,
            ),
            (RECIPE.replace("\"count\"", "\"title\""), RecipeError::Shape),
            (RECIPE.replace("Count: ", "Title: "), RecipeError::Marker),
            (RECIPE.replace("Count: ", " "), RecipeError::Marker),
            (" ".repeat(MAX_RECIPE_BYTES + 1), RecipeError::Size),
        ] {
            assert_eq!(
                CompiledRecipe::compile(bad.as_bytes()).err(),
                Some(expected)
            );
        }
    }
}
