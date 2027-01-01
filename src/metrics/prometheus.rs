use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::sync::Mutex;

static METRICS: LazyLock<Mutex<MetricsRegistry>> =
    LazyLock::new(|| Mutex::new(MetricsRegistry::default()));

#[derive(Default)]
struct MetricsRegistry {
    requests: BTreeMap<(String, String, String, String), u64>,
    tokens: BTreeMap<(String, String, String), u64>,
    latencies: BTreeMap<(String, String), (u64, f64)>,
    route_attempts: BTreeMap<(String, String, String), u64>,
    provider_health: BTreeMap<(String, String), f64>,
    breaker_states: BTreeMap<(String, String), f64>,
    quota_remaining: BTreeMap<String, f64>,
    discovery_runs: BTreeMap<(String, String), u64>,
    estimated_cost: BTreeMap<(String, String, String), f64>,
    pricing_refresh: BTreeMap<(String, String), u64>,
    pricing_age_seconds: BTreeMap<String, f64>,
    unknown_price: BTreeMap<(String, String), u64>,
    project_requests: BTreeMap<(String, String, String), u64>,
    project_tokens: BTreeMap<(String, String), u64>,
    project_estimated_cost: BTreeMap<String, f64>,
    extraction_decisions: BTreeMap<&'static str, u64>,
    agent_decisions: BTreeMap<(String, String, String), u64>,
    classifier_outcomes: BTreeMap<String, u64>,
    pin_outcomes: BTreeMap<String, u64>,
    internal_tokens: BTreeMap<(String, String), u64>,
    internal_cost: BTreeMap<String, f64>,
    affinity_sessions: f64,
    affinity_rejections: BTreeMap<String, u64>,
}

/// Register a request metric.
pub fn record_request(provider: &str, model: &str, endpoint: &str, status: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .requests
            .entry((
                provider.into(),
                model.into(),
                endpoint.into(),
                status.into(),
            ))
            .or_default() += 1;
    }
}

/// Register token usage.
pub fn record_tokens(provider: &str, model: &str, token_type: &str, count: u32) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .tokens
            .entry((provider.into(), model.into(), token_type.into()))
            .or_default() += count as u64;
    }
}

/// Record request latency.
pub fn record_latency(provider: &str, endpoint: &str, latency_ms: f64) {
    if let Ok(mut metrics) = METRICS.lock() {
        let entry = metrics
            .latencies
            .entry((provider.into(), endpoint.into()))
            .or_default();
        entry.0 += 1;
        entry.1 += latency_ms / 1000.0;
    }
}

/// Record all completion metrics for a request under a single mutex lock.
#[allow(clippy::too_many_arguments)]
pub fn record_completed_usage(
    provider: &str,
    model: &str,
    endpoint: &str,
    status: &str,
    project_id: &str,
    input_tokens: u32,
    output_tokens: u32,
    cost_confidence: &str,
    amount_usd: f64,
) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .requests
            .entry((
                provider.into(),
                model.into(),
                endpoint.into(),
                status.into(),
            ))
            .or_default() += 1;
        *metrics
            .tokens
            .entry((provider.into(), model.into(), "input".into()))
            .or_default() += input_tokens as u64;
        *metrics
            .tokens
            .entry((provider.into(), model.into(), "output".into()))
            .or_default() += output_tokens as u64;
        *metrics
            .estimated_cost
            .entry((provider.into(), model.into(), cost_confidence.into()))
            .or_default() += amount_usd;
        *metrics
            .project_requests
            .entry((project_id.into(), endpoint.into(), status.into()))
            .or_default() += 1;
        *metrics
            .project_tokens
            .entry((project_id.into(), "input".into()))
            .or_default() += input_tokens as u64;
        *metrics
            .project_tokens
            .entry((project_id.into(), "output".into()))
            .or_default() += output_tokens as u64;
        *metrics
            .project_estimated_cost
            .entry(project_id.into())
            .or_default() += amount_usd;
    }
}

/// Record a route attempt outcome.
pub fn record_route_attempt(provider: &str, model: &str, outcome: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .route_attempts
            .entry((provider.into(), model.into(), outcome.into()))
            .or_default() += 1;
    }
}

/// Record provider health state.
pub fn record_provider_health(provider: &str, state: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        metrics
            .provider_health
            .insert((provider.into(), state.into()), 1.0);
    }
}

/// Record circuit breaker state.
pub fn record_breaker_state(provider: &str, state: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        metrics
            .breaker_states
            .insert((provider.into(), state.into()), 1.0);
    }
}

/// Record quota remaining for a provider.
pub fn record_quota_remaining(provider: &str, remaining: f64) {
    if let Ok(mut metrics) = METRICS.lock() {
        metrics.quota_remaining.insert(provider.into(), remaining);
    }
}

/// Record a discovery run for a provider.
pub fn record_discovery_run(provider: &str, status: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .discovery_runs
            .entry((provider.into(), status.into()))
            .or_default() += 1;
    }
}

/// Record estimated spend for a completed request.
pub fn record_estimated_cost(provider: &str, model: &str, confidence: &str, amount_usd: f64) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .estimated_cost
            .entry((provider.into(), model.into(), confidence.into()))
            .or_default() += amount_usd;
    }
}

/// Record a pricing refresh attempt.
pub fn record_pricing_refresh(provider: &str, status: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .pricing_refresh
            .entry((provider.into(), status.into()))
            .or_default() += 1;
    }
}

/// Record the age of a provider pricing source.
pub fn record_pricing_age(provider: &str, age_seconds: f64) {
    if let Ok(mut metrics) = METRICS.lock() {
        metrics
            .pricing_age_seconds
            .insert(provider.into(), age_seconds);
    }
}

/// Record paid usage where no price is known.
pub fn record_unknown_price(provider: &str, model: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .unknown_price
            .entry((provider.into(), model.into()))
            .or_default() += 1;
    }
}

/// Record project-attributed request usage without exposing API keys.
pub fn record_project_usage(
    project_id: &str,
    endpoint: &str,
    status: &str,
    input_tokens: u32,
    output_tokens: u32,
    amount_usd: f64,
) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .project_requests
            .entry((project_id.into(), endpoint.into(), status.into()))
            .or_default() += 1;
        *metrics
            .project_tokens
            .entry((project_id.into(), "input".into()))
            .or_default() += input_tokens as u64;
        *metrics
            .project_tokens
            .entry((project_id.into(), "output".into()))
            .or_default() += output_tokens as u64;
        *metrics
            .project_estimated_cost
            .entry(project_id.into())
            .or_default() += amount_usd;
    }
}

pub(crate) fn record_extraction_decision(outcome: &'static str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics.extraction_decisions.entry(outcome).or_default() += 1;
    }
}

pub fn record_agent_decision(source: &str, tier: &str, phase: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .agent_decisions
            .entry((source.into(), tier.into(), phase.into()))
            .or_default() += 1;
    }
}

pub fn record_classifier_outcome(outcome: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .classifier_outcomes
            .entry(outcome.into())
            .or_default() += 1;
    }
}

pub fn record_pin_outcome(outcome: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics.pin_outcomes.entry(outcome.into()).or_default() += 1;
    }
}

pub fn record_affinity_rejection(code: &str) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics.affinity_rejections.entry(code.into()).or_default() += 1;
    }
}

pub fn record_affinity_sessions(active: usize) {
    if let Ok(mut metrics) = METRICS.lock() {
        metrics.affinity_sessions = active as f64;
    }
}

pub fn record_internal_usage(
    purpose: &str,
    confidence: &str,
    input_tokens: u32,
    output_tokens: u32,
    amount_usd: f64,
) {
    if let Ok(mut metrics) = METRICS.lock() {
        *metrics
            .internal_tokens
            .entry((purpose.into(), "input".into()))
            .or_default() += input_tokens as u64;
        *metrics
            .internal_tokens
            .entry((purpose.into(), "output".into()))
            .or_default() += output_tokens as u64;
        *metrics.internal_cost.entry(confidence.into()).or_default() += amount_usd;
    }
}

/// Render all metrics as Prometheus text format.
pub fn render_metrics() -> String {
    use std::fmt::Write;
    let mut output = String::new();
    let metrics = METRICS.lock().ok();

    writeln!(
        output,
        "# HELP tokenscavenger_requests_total Total number of proxy requests"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_requests_total counter").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, model, endpoint, status), value) in &metrics.requests {
            writeln!(output, "tokenscavenger_requests_total{{provider=\"{provider}\",model=\"{model}\",endpoint=\"{endpoint}\",status=\"{status}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_request_latency_seconds Request latency histogram"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_request_latency_seconds histogram"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, endpoint), (count, sum)) in &metrics.latencies {
            writeln!(output, "tokenscavenger_request_latency_seconds_count{{provider=\"{provider}\",endpoint=\"{endpoint}\"}} {count}").ok();
            writeln!(output, "tokenscavenger_request_latency_seconds_sum{{provider=\"{provider}\",endpoint=\"{endpoint}\"}} {sum}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_tokens_total Total tokens processed"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_tokens_total counter").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, model, token_type), value) in &metrics.tokens {
            writeln!(output, "tokenscavenger_tokens_total{{provider=\"{provider}\",model=\"{model}\",type=\"{token_type}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_route_attempts_total Route attempt outcomes"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_route_attempts_total counter").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, model, outcome), value) in &metrics.route_attempts {
            writeln!(output, "tokenscavenger_route_attempts_total{{provider=\"{provider}\",model=\"{model}\",outcome=\"{outcome}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_provider_health_state Provider health state gauge"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_provider_health_state gauge").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, state), value) in &metrics.provider_health {
            writeln!(output, "tokenscavenger_provider_health_state{{provider=\"{provider}\",state=\"{state}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_provider_breaker_state Circuit breaker state gauge"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_provider_breaker_state gauge").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, state), value) in &metrics.breaker_states {
            writeln!(output, "tokenscavenger_provider_breaker_state{{provider=\"{provider}\",state=\"{state}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_quota_remaining Quota remaining per provider"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_quota_remaining gauge").ok();
    if let Some(metrics) = metrics.as_ref() {
        for (provider, value) in &metrics.quota_remaining {
            writeln!(
                output,
                "tokenscavenger_quota_remaining{{provider=\"{provider}\"}} {value}"
            )
            .ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_discovery_runs_total Discovery runs per provider"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_discovery_runs_total counter").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, status), value) in &metrics.discovery_runs {
            writeln!(output, "tokenscavenger_discovery_runs_total{{provider=\"{provider}\",status=\"{status}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_estimated_cost_usd_total Estimated request cost in USD"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_estimated_cost_usd_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, model, confidence), value) in &metrics.estimated_cost {
            writeln!(output, "tokenscavenger_estimated_cost_usd_total{{provider=\"{provider}\",model=\"{model}\",confidence=\"{confidence}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_pricing_refresh_total Pricing refresh attempts"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_pricing_refresh_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, status), value) in &metrics.pricing_refresh {
            writeln!(output, "tokenscavenger_pricing_refresh_total{{provider=\"{provider}\",status=\"{status}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_pricing_age_seconds Age of the active pricing source"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_pricing_age_seconds gauge").ok();
    if let Some(metrics) = metrics.as_ref() {
        for (provider, value) in &metrics.pricing_age_seconds {
            writeln!(
                output,
                "tokenscavenger_pricing_age_seconds{{provider=\"{provider}\"}} {value}"
            )
            .ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_usage_unknown_price_total Paid usage events without known pricing"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_usage_unknown_price_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((provider, model), value) in &metrics.unknown_price {
            writeln!(output, "tokenscavenger_usage_unknown_price_total{{provider=\"{provider}\",model=\"{model}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_project_requests_total Total number of project-attributed requests"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_project_requests_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((project_id, endpoint, status), value) in &metrics.project_requests {
            writeln!(output, "tokenscavenger_project_requests_total{{project_id=\"{project_id}\",endpoint=\"{endpoint}\",status=\"{status}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_project_tokens_total Total project-attributed tokens"
    )
    .ok();
    writeln!(output, "# TYPE tokenscavenger_project_tokens_total counter").ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((project_id, token_type), value) in &metrics.project_tokens {
            writeln!(output, "tokenscavenger_project_tokens_total{{project_id=\"{project_id}\",type=\"{token_type}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_project_estimated_cost_usd_total Estimated project-attributed request cost in USD"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_project_estimated_cost_usd_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for (project_id, value) in &metrics.project_estimated_cost {
            writeln!(output, "tokenscavenger_project_estimated_cost_usd_total{{project_id=\"{project_id}\"}} {value}").ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_extraction_decisions_total Local recipe outcomes"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_extraction_decisions_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for (outcome, value) in &metrics.extraction_decisions {
            writeln!(
                output,
                "tokenscavenger_extraction_decisions_total{{outcome=\"{outcome}\"}} {value}"
            )
            .ok();
        }
    }

    writeln!(
        output,
        "# HELP tokenscavenger_agent_decisions_total Adaptive routing decisions"
    )
    .ok();
    writeln!(
        output,
        "# TYPE tokenscavenger_agent_decisions_total counter"
    )
    .ok();
    if let Some(metrics) = metrics.as_ref() {
        for ((source, tier, phase), value) in &metrics.agent_decisions {
            writeln!(output, "tokenscavenger_agent_decisions_total{{source=\"{source}\",tier=\"{tier}\",phase=\"{phase}\"}} {value}").ok();
        }
        for (outcome, value) in &metrics.classifier_outcomes {
            writeln!(
                output,
                "tokenscavenger_classifier_outcomes_total{{outcome=\"{outcome}\"}} {value}"
            )
            .ok();
        }
        for (outcome, value) in &metrics.pin_outcomes {
            writeln!(
                output,
                "tokenscavenger_affinity_pin_outcomes_total{{outcome=\"{outcome}\"}} {value}"
            )
            .ok();
        }
        for (code, value) in &metrics.affinity_rejections {
            writeln!(
                output,
                "tokenscavenger_affinity_rejections_total{{code=\"{code}\"}} {value}"
            )
            .ok();
        }
        writeln!(
            output,
            "tokenscavenger_affinity_sessions {}",
            metrics.affinity_sessions
        )
        .ok();
        for ((purpose, token_type), value) in &metrics.internal_tokens {
            writeln!(output, "tokenscavenger_internal_tokens_total{{purpose=\"{purpose}\",type=\"{token_type}\"}} {value}").ok();
        }
        for (confidence, value) in &metrics.internal_cost {
            writeln!(
                output,
                "tokenscavenger_internal_cost_usd_total{{confidence=\"{confidence}\"}} {value}"
            )
            .ok();
        }
    }

    writeln!(output, "# HELP tokenscavenger_build_info Build information").ok();
    writeln!(output, "# TYPE tokenscavenger_build_info gauge").ok();
    writeln!(
        output,
        "tokenscavenger_build_info{{version=\"{}\",rust=\"{}\"}} 1",
        env!("CARGO_PKG_VERSION"),
        option_env!("RUSTC_VERSION").unwrap_or("unknown")
    )
    .ok();

    output
}
