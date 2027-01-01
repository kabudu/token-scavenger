# Changelog

All notable changes to TokenScavenger will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Fixed

## [0.9.1] - 2026-12-31

### Added

- Built-in `openai` paid fallback provider supporting chat completions (including GPT-5+/o-series `max_completion_tokens` and sampling-parameter handling), native embeddings, pricing catalog normalization, and `/v1/models` discovery.
- Consolidated `GET /admin/analytics/dashboard` endpoint and immutable cached `/ui/app.css` asset with gzip response compression.

### Changed

- Redesigned the operator dashboard with light and dark themes, smooth area traffic chart, KPI sparklines, scavenging ratio ring, provider share donut, priority routing latency bars, and structured filterable live routing stream cards.
- Upgraded the Chat Tester model selector to a searchable Select2-style combobox.
- Refreshed curated models and shipped smart model groups to replace retired OpenRouter, Cerebras, Mistral, and Z AI model IDs via a migration that preserves operator edits.
- Optimized SQLite and hot-path routing performance: WAL tuning and missing composite indexes, transactional startup seeding, consolidated single-query candidate loading and request-stat queries, hoisted project budget snapshots, batched request trace writes, debounced API key `last_used_at` updates, lock-free `ProviderRegistry` reads, zero-allocation prompt sizing, and `BytesMut` typed SSE parsing.
- Upgraded Rust (`sqlx 0.9`, `tower-http 0.7`, `aes-gcm 0.11`, `sha2 0.11`, `zip 9.10`, `tokio 1.55`) and docs (`tailwindcss 4.3`, `typescript 7.1`, `sirv-cli`) dependencies to latest stable versions with zero `cargo audit` / `pnpm audit` vulnerabilities.

### Fixed

- Deduplicated active `model_pricing` rows and added a partial unique index to prevent duplicate pricing row accumulation on startup and refresh.
- Dropped `DashMap` mutable shard locks before `.await` in provider health updates, bounded Prometheus latency storage and UI session TTLs, and handled OpenAI `"usage": null` SSE chunks cleanly.

## [0.9.0] - 2026-12-12

TokenScavenger can now handle repeated, fixed-layout extraction requests locally, saving model calls while keeping the usual provider route for unfamiliar inputs.

### Added

- Opt in from **Extraction** to learn from live JSON chat requests and approve a verified recipe for one project and model group.
- Compile recipes offline and check them against separate examples before deployment.
- Inspect extraction decisions in request traces.

### Getting started

Learning is off by default. Choose a dedicated group that returns flat JSON objects with string values. Use non-sensitive prompts and boilerplate because approved templates enter configuration and snapshots. See the [extraction guide](https://github.com/kabudu/token-scavenger/blob/v0.9.0/documentation/extraction-compiler.md).

### Changed

- Redesigned the operator UI with responsive tables, local charts, searchable audit history and filterable live logs.

### Fixed

- Restricted recipe configuration and rollback permissions, masked the master key in configuration responses and rejected empty master credentials in external identity mode.
- Escaped provider, pricing and group values in the admin UI. Runtime overrides now use atomic replacement with private file permissions on Unix.

## [0.8.0] - 2026-10-10

### Added

- Added a built-in `mlx` provider adapter (alias `mlx-lm`) for the Apple Silicon `mlx-lm` OpenAI-compatible server, with a curated seed for `prism-ml/Ternary-Bonsai-27B-mlx-2bit` and local-only routing treatment.
- Added read-only MLX runtime/server detection and status via `tokenscavenger mlx status`, `GET /admin/mlx/status`, and a Providers-view card, plus a `documentation/mlx.md` install/run guide. Detection never installs, downloads, starts, or stops anything.

### Changed

### Fixed

## [0.7.0] - 2026-10-10

### Added

- Seeded task-category smart model groups out of the box: `chat:default`,
  `longctx:frontier`, `agent-economy`, `agent-standard`, and `agent-advanced`,
  alongside the refreshed `fast:chat`, `cheap:code`, `reasoning:deep`,
  `vision:balanced`, and `free:openrouter` groups.
- Seeded a Google `gemini-embedding-001` catalog row so `/v1/embeddings` is
  routable on fresh databases; Google discovery now also retains
  `embedContent` models instead of dropping them.

### Changed

- Refreshed the curated model catalog to October 2026 free-tier IDs (Groq
  GPT-OSS plus Compound, Gemini 2.5 Flash-class, Cerebras Llama 3.3/Qwen3,
  OpenRouter `:free` rotation including North Mini Code, GLM-4.5 Flash) and
  removed retired IDs. A database migration refreshes pristine seeded groups
  and prunes the retired `preview:ox-alpha` / `preview:union-alpha` groups.
- OpenRouter discovery now returns only free models (`openrouter/free`,
  `:free` suffix, or zero-price `pricing.prompt`).

### Fixed

- Fixed the Google adapter silently dropping image parts from multipart chat
  messages; data-URL images are now sent as Gemini `inlineData`, so vision
  requests through Google actually see the image.
- Fixed `/v1/embeddings` returning 503 for valid embedding models that had no
  catalog row, since only models with an explicit table row are routable.

## [0.6.1] - 2026-09-22

### Added

### Changed

### Fixed

- Packaged the macOS binary at the archive root so manual unzip and Homebrew installation find it.

## [0.6.0] - 2026-09-22

### Added

- Added opt-in subtask routing under `[routing.agent]`. Named profiles map task labels onto economy, standard, and advanced model groups, with process-local affinity for a single subtask. The feature is disabled by default. Automatic classification is implemented and experimental; rules mode does not call a classifier. See `documentation/agent-routing.md`.

### Changed

- Policy scoring loads latency, failure rate, model capability, and price rows in batches. The weights and the price-source winner are unchanged.

### Fixed

- A dropped chat stream no longer marks an affinity pin complete. The next required tool continuation of that subtask returns `409 session_state_unavailable`.
- Updated the public website metadata, release copy, and manual installation commands to reference v0.5.0.

## [0.5.0] - 2026-09-16

### Added

- Added the operator-overridable `preview:union-alpha` model group for OpenRouter's temporary Union Alpha stealth preview (upstream `stealth/union-alpha`), with curated fallback metadata, a 180-second default first-content stream timeout, and the same data-retention guidance as `preview:ox-alpha`.

### Changed

### Fixed

## [0.4.2] - 2026-08-23

### Added

- Added an opt-in streaming compatibility recovery that retries an empty upstream stream once as a same-provider, same-model non-streaming request before returning a normalized SSE response.

### Changed

- Updated the public website metadata and manual installation commands for v0.4.2.

### Fixed

- Corrected OpenAI-compatible streamed tool-call indexing so the choice index remains zero while each tool call receives its own nested index.

## [0.4.1] - 2026-08-22

### Added

- Documented authenticated Cloudflare Quick Tunnels for Cursor and other external OpenAI-compatible harnesses that cannot call local endpoints directly.
- Added bounded daily operational log files beside the SQLite database by default, with configurable path and retained-file count.
- Added requested-model, provider/model, and upstream-model first-content timeout overrides, including a 180-second out-of-box timeout for `preview:ox-alpha`.

### Changed

- Deduplicated identical authentication warnings for 60 seconds while retaining every rejection and debug-level diagnostics.
- Added separate first-upstream-event, first-meaningful-content, and total-attempt latency trace timings for streaming diagnostics.

### Fixed

- Updated the public website metadata, release copy, and manual installation commands to reference v0.4.0.
- Persisted redacted streaming failure codes and summaries in request logs and route traces so timeout, empty-stream, provider, quota, and rate-limit failures remain diagnosable.

## [0.4.0] - 2026-08-21

### Added

- Added the operator-overridable `free:openrouter` model group backed by OpenRouter's stable free-model router.
- Added the isolated `preview:ox-alpha` model group for OpenRouter's temporary Ox Alpha stealth preview, including curated capability metadata and explicit data-retention guidance.

### Changed

- Updated OpenRouter documentation to distinguish durable free routing from temporary stealth previews.
- Refined model intelligence pills and moved request-trace details into an accessible right-side drawer.
- Normalized changelog bullets to one physical source line for cleaner review diffs.

### Fixed

- Updated provider config parsing to satisfy current Clippy guidance without changing empty or redacted-value handling.
- Fixed streaming requests to respect the configured request timeout instead of imposing a 15-second first-content cap.
- Fixed embedded OpenRouter SSE rate-limit errors so clients receive OpenAI-compatible error events and request traces record `429 rate_limited` outcomes.
- Fixed stream-silence hints so they cannot suppress the only available route in a model group.
- Fixed the System Stream so active HTTP requests reliably emit redacted method, path, status, latency, and request-ID events.

## [0.3.9] - 2026-06-23

### Added

- Added project-scoped OpenAI-compatible API keys with show-once key issuance, hash-only storage, revocation, expiration/grace rotation metadata, per-project and key-level budgets, provider/model-group/privacy restrictions, usage attribution, CSV exports, project diagnostics, Prometheus project metrics, and an admin UI Projects view.
- Added an in-app Projects usage panel and inline policy summaries so operators can see model-group, provider, privacy, paid-fallback, and usage attribution without opening raw JSON exports.

### Changed

### Fixed

## [0.3.8] - 2026-06-21

### Added

### Changed

- Replaced the admin UI's full-width update banner with a compact TokenScavenger-orange header widget beside the health status pill.

### Fixed

- Release `checksums.txt` files now list bare asset filenames so v0.3.5 self-update clients can verify and apply newer releases.

## [0.3.7] - 2026-06-21

### Added

### Changed

- Refreshed README and deployment guidance for Homebrew-first installs, self-update testing, and current v0.3.6 deployment examples.

### Fixed

- Fixed the admin Chat Tester so the `Default` model selection resolves to an enabled discovered chat model instead of sending the literal model `default`.

## [0.3.6] - 2026-06-21

### Added

### Changed

- The release workflow now updates `kabudu/homebrew-tap` automatically after publishing release artifacts.
- Self-update checks are enabled by default and passive check failures now return a diagnostic status instead of disrupting the admin UI.

### Fixed

- Updated the in-repository Homebrew formula copy to the current v0.3.5 release artifact URLs and checksums.
- Self-update checksum verification now accepts the `dist/...` paths emitted in release `checksums.txt` files.

## [0.3.5] - 2026-06-21

### Added

### Changed

### Fixed

- Completed the Homebrew packaging with release artifact checksums and formula validation.
- Replaced the Kubernetes deployment image placeholder with a concrete local image tag and documented registry retagging for remote clusters.

## [0.3.4] - 2026-06-21

### Added

- Added role-aware admin authorization with read-only, operator, config editor, credential manager, and admin roles.
- Added external identity support for the admin UI/API through trusted reverse-proxy headers, enabling Google, GitHub, Microsoft, and OSS OIDC providers through proxies such as oauth2-proxy, Dex, Authelia, Keycloak, and Zitadel.
- Added `GET /admin/whoami` for validating the authenticated admin principal, auth source, resolved role, and credential-management permission.
- Added encrypted credential persistence for runtime overrides using an operator-supplied AES-GCM key.
- Added opt-in self-update checks and apply flow through the admin API/UI, with checksum verification and same-argument restart.
- Added configurable retention windows for usage, health, audit, and request trace data.
- Added Homebrew formula and Kubernetes manifest starters.
- Added release SBOM generation and GitHub artifact provenance attestations.

### Changed

- Documented restore drills, migration rollback guidance, and release verification surfaces for deployment operators.

### Fixed

## [0.3.3] - 2026-06-21

### Added

- Added an operator-grade observability workflow with durable request trace timelines, time-window success/429/fallback/token/cost analytics, an incident feed, redacted diagnostic bundle export, and `/ui/observability`.
- Added ready-to-import Grafana dashboard and Prometheus alert starters under `monitoring/`.

### Changed

- Updated the roadmap status for the shipped v0.2.0 policy engine tidy-up.

### Fixed

## [0.3.2] - 2026-06-20

### Added

- Added a Model Intelligence Layer with normalized model families, task tags, modalities, context-window metadata, reasoning/vision/tool/JSON capability signals, and catalog freshness scoring.
- Added built-in smart model groups for `fast:chat`, `cheap:code`, `reasoning:deep`, and `vision:balanced`.

### Changed

- `/v1/models`, `/admin/models`, the Models UI, and route-plan diagnostics now expose model intelligence metadata for easier provider/model comparison.

### Fixed

- Chat and streaming route planning now reroutes before upstream calls when a model cannot satisfy requested tools, JSON mode, vision input, or known context-window requirements.

## [0.3.1] - 2026-06-20

### Added

### Changed

- Replaced the README architecture overview with an SVG diagram using the TokenScavenger logo color theme.

### Fixed

- Fixed route planning so persisted per-model endpoint capabilities are enforced for chat, streaming, and embeddings routes.
- Fixed local provider embedding support to use bounded background capability probing with explicit enabled/disabled overrides.
- Fixed embeddings fallback diagnostics so non-success upstream responses preserve provider error bodies instead of masking them as JSON parse failures.
- Fixed Prometheus build metadata to report the running package version instead of hard-coded v0.1.0 labels.

## [0.3.0] - 2026-06-19

### Added

- Added first-class local OpenAI-compatible provider adapters for generic local servers, Ollama, llama.cpp server, and LM Studio, including chat, streaming, model discovery, routing, health, fallback, usage, and metrics integration through the normal provider path.

### Changed

### Fixed

## [0.2.0] - 2026-05-31

### Added

- Added policy-based routing objectives for `min_cost`, `min_latency`, `balanced`, `quality_first`, and `local_only`, with per-model-group objective overrides.
- Added hard routing budgets for estimated spend per request, per day, per provider/day, and per model-group/day.
- Added route-plan scoring diagnostics with cost, latency, reliability, context-window, quality, operator-priority, and budget skip details.
- Added deterministic policy-engine coverage for budget enforcement, paid-fallback gating, tie-breaking, local-only routing, context-window scoring, and Hermes-style agentic tool routing.

### Changed

- Chat, streaming chat, and embeddings route planning now score eligible provider/model candidates using estimated cost, observed latency, recent failure rate, context window, capabilities, and operator priority.
- Curated and discovered model metadata now preserves context-window hints for policy scoring.

### Fixed

## [0.1.8] - 2026-05-10

### Added

- Added release workflow automation that promotes `[Unreleased]` changelog entries into a dated release section and uses that section as the GitHub release notes.

### Changed

- Non-positive client `max_tokens` values are now normalized to `1` at the API boundary so provider fallbacks never receive invalid negative token limits.
- OpenAI-compatible and Gemini adapters now omit absent token-limit fields instead of forwarding JSON `null` values to upstream providers.
- OpenAI-compatible providers now retry once with `max_tokens: 1` when an upstream rejects an omitted token limit as zero or missing, while negative context-budget errors fall through to the next planned model without a doomed same-model retry.
- Graceful shutdown now signals Axum immediately, then drains background tasks and closes SQLite after the HTTP server stops.
- HTTP shutdown now has a bounded drain window so open SSE/streaming connections cannot prevent the process from completing shutdown.
- Streaming fallback now logs each provider/model attempt as it starts and advances to the next planned attempt if no content arrives within a bounded pre-content timeout.
- Recent negative context-budget failures are remembered per provider/model and prompt size so equal-or-larger prompts skip doomed attempts without blocking shorter fresh sessions.
- Recent streaming attempts that time out or end before content are remembered per provider/model and prompt size for a short TTL, avoiding repeated silent attempts while preserving routing for smaller fresh sessions.
- Recent upstream rate limits are remembered per provider/model for a short TTL, using `Retry-After` when available, so repeated requests skip known limited attempts instead of hammering the same route.

### Fixed

## [0.1.7] - 2026-05-08

### Added

- Added model-group targets that can mix portable model IDs with provider-qualified `{ provider, model }` entries, preserving ordered fallback while allowing explicit upstream pinning.
- Added admin UI support for model-group target modes, with separate "Any provider" and "Specific provider" selection flows.

### Changed

- Updated route-plan and streaming diagnostics to log full provider/model attempt labels, making provider-qualified and cross-provider model-group routing easier to audit.
- Updated tool-request routing to preserve operator/model-group order among tool-capable attempts instead of reshuffling by provider reliability rank.
- Updated streaming failure handling to surface upstream errors that occur before any response content is emitted, including provider rate-limit details.
- Treat upstream token-per-minute/request-size `413 rate_limit_exceeded` errors as rate limits so they drive request fallback and preserve the upstream diagnostic body.
- Rate-limit and quota errors no longer poison provider health for later attempts; they remain per-request fallback signals.
- Updated model-group documentation with both portable model ID and provider-qualified target examples.

### Fixed

- Fixed admin "Deploy Configuration" so redacted provider API keys are treated as display masks and the existing stored secret is preserved.
- Fixed Google Gemini tool-call requests by translating OpenAI tool definitions to Gemini `functionDeclarations` and `toolConfig` instead of forwarding the OpenAI `type/function` shape.
- Fixed Google Gemini tool-result continuation requests by translating OpenAI `role: "tool"` messages into Gemini `functionResponse` parts.
- Fixed SSE parsing to accept compact `data:{...}` frames as well as `data: {...}` frames.
- Fixed route-plan and streaming model-group expansion so provider-qualified targets are routed only through their configured provider.

## [0.1.6] - 2026-05-08

### Added

### Changed

- Improved streaming route diagnostics with selected model IDs so fallback attempts are explainable when model groups span multiple providers.
- Added tool-aware route reprioritization for chat requests with OpenAI `tools` so agentic clients prefer providers/models with more reliable tool-call behavior without requiring a separate model group.

### Fixed

- Fixed streaming chat routing so disabled or undiscovered provider/model pairs are filtered before upstream calls, matching non-streaming routing behavior.
- Fixed empty streaming attempts being treated as successful completions before any content or tool-call delta was forwarded, allowing fallback to continue to the next planned attempt.
- Fixed OpenAI-compatible streamed tool calls by forwarding `delta.tool_calls` chunks instead of treating tool-call-only streams as empty responses.
- Fixed OpenAI-compatible tool continuation requests by preserving `assistant.tool_calls` and `tool.tool_call_id` fields when forwarding message history to upstream providers.
- Improved authentication failure logs with method, path, and header-presence metadata while continuing to avoid logging API key material.

## [0.1.5] - 2026-05-07

### Added

### Changed

### Fixed

- Fixed model discovery persistence for file-configured providers by seeding provider rows before discovery and recording only persisted model counts.
- Fixed provider hot-reload persistence so base URLs and free-only mode are stored with provider rows before model discovery refreshes.
- Fixed first-run provider saves so model discovery runs immediately after providers are added and the Models page has server-rendered fallback rows.
- Fixed the admin Models page to request `/admin/models` on load instead of relying only on model JSON embedded in the page HTML.
- Fixed streaming chat completions so usage chunks are recorded in token usage metrics and cost accounting, including requests sent from the Chat Tester.
- Added the running binary version to `/readyz` so setup does not silently apply configuration to an older incompatible process.

## [0.1.4] - 2026-05-07

### Added

### Changed

### Fixed

- Improved first-run setup behavior when TokenScavenger is already running by hot-reloading the generated config into the live server instead of requiring a manual process kill and restart.

## [0.1.3] - 2026-05-07

### Added

### Changed

### Fixed

- Improved first-run startup behavior when the configured bind address is already in use, replacing the raw OS error with an actionable message.
- Fixed admin UI access when a master API key is configured by enabling browser session auth during setup and adding a `/ui/login` flow.
- Fixed empty admin model catalogs by returning the curated model catalog and overlaying discovered database rows instead of relying on DB rows only.

## [0.1.2] - 2026-05-06

### Added

### Changed

- Updated the release workflow to sign and notarize the macOS ARM64 binary using Apple Developer ID credentials, distributed as a notarized zip archive.
- Updated README, marketing site, and generated release notes for the notarized macOS archive install flow.

### Fixed

## [0.1.1] - 2026-05-06

### Added

### Changed

- Added a sticky marketing site header and a compact tabbed install section for macOS, Linux, and Windows release binaries.

### Fixed

- Fixed Windows release builds by gating Unix-only shutdown signal handling behind Unix targets.

## [0.1.0] - 2026-05-06

### Added

- OpenAI-compatible API surface for `POST /v1/chat/completions`, streaming chat completions, `POST /v1/embeddings`, and `GET /v1/models`.
- Health, readiness, metrics, admin, and embedded operator UI routes.
- Single-binary Axum/Tokio runtime backed by SQLite with WAL mode, migrations, usage accounting, health events, audit entries, and retention-ready timestamps.
- Provider adapter framework with shared OpenAI-compatible helpers, provider capabilities, auth handling, model discovery, response normalization, rate-limit classification, and streaming support.
- Fourteen built-in provider integrations: Groq, Google Gemini, OpenRouter, Cloudflare Workers AI, Cerebras, NVIDIA NIM, Cohere, Mistral AI, GitHub Models, HuggingFace, ZAI/Zhipu AI, SiliconFlow, DeepSeek, and xAI/Grok.
- Free-first routing with configurable provider order, model groups, model enablement, model priority, health filtering, circuit breakers, retry/backoff behavior, and explicit paid fallback policy.
- OpenAI-style error responses with upstream rate-limit exhaustion surfaced as `429 rate_limit_exceeded` or `quota_exhausted`, and non-rate-limit route exhaustion surfaced as `503 route_exhausted`.
- Runtime config hot reload through the admin API and web UI, including server, routing, resilience, provider, model, and model group changes.
- Runtime overrides persisted to a sidecar `.overrides.toml` file and merged back on startup.
- First-run guided setup wizard and interactive `tokenscavenger config` editor.
- `tokenscavenger service install` and `tokenscavenger service uninstall` commands for macOS LaunchAgent installation/removal and Linux systemd command generation.
- Embedded operator UI with dashboard, providers, models, routing, usage, analytics, health, logs, config, and audit views.
- Dashboard analytics auto-refresh and a provider management flow for adding and testing providers from the UI.
- Prometheus metrics, structured request-path logging, live log streaming, request IDs, and secret redaction in logs/UI/API responses.
- Release workflow for GitHub Actions with Linux, macOS ARM64, and Windows binaries plus SHA256 checksums.
- CI workflow with formatting, clippy, build, tests, integration tests, benchmark smoke, and cross-build checks.
- Documentation set covering getting started, configuration, API behavior, provider matrix, deployment, contributing, roadmap, pull request template, changelog, and the marketing website in `docs/`.
- Price refresh for supported LLM providers and models

### Changed

- Moved long-form project documentation from the marketing `docs/` site into the repository `documentation/` folder.
- Expanded project positioning from free-tier-only routing to free-first routing with explicit opt-in paid fallback.
- Updated provider catalog, setup wizard, README, provider matrix, and marketing site to reflect the direct DeepSeek and xAI/Grok paid fallback integrations.
- Updated route-plan explanations to include resolved model groups, paid fallback eligibility, model enablement, health, breaker state, and filtering reasons.
- Updated usage accounting to distinguish free-tier and paid fallback provider attempts.
- Updated the release workflow to support creating a release from the current `Cargo.toml` version as well as patch/minor/major bumps.
- Updated README and CONTRIBUTING links to point at `documentation/` and `ROADMAP.md`.

### Fixed

- Returned OpenAI-compatible `429` responses when all exhausted routes failed because of upstream rate limits or quota exhaustion.
- Preserved `Retry-After` hints when upstream providers expose reliable rate-limit reset metadata.
- Enforced the invariant that providers marked `free_only = false` are not routed unless `[routing].allow_paid_fallback = true`.
- Prevented disabled providers and disabled models from being selected during routing.
- Improved route exhaustion accounting so failed requests record the appropriate status and HTTP status.
- Fixed the marketing website preview route so `pnpm run preview` serves the site instead of returning `Cannot GET //`.
- Added dashboard analytics auto-refresh so operators do not need to manually reload the UI.
- Added a scroll-to-top control on the marketing website for easier navigation.
- Removed stale public-facing placeholders from contributor documentation.
