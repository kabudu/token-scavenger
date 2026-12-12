# Learn local extraction from live traffic

Use a dedicated, enabled ordinary model group and an existing project key. Learning is off by default. An authenticated administrator opts in once per workflow. The application continues sending normal non-streaming chat requests with one system message, one text user message and `response_format: {"type":"json_object"}`. Use zero or omitted temperature and omit tools, token caps and other options.

## Use the dashboard

Sign into the admin UI as an administrator and open **Extraction** in the sidebar. Browser login requires `server.ui_session_auth = true` with a master key, or an authenticated administrator identity.

1. Choose your project and an allowed model group. Select **Start learning**. Continue using your application normally.
2. Watch the training and model agreement counters. The page refreshes every four seconds while visible. You can leave and return before expiry. Cancel to discard samples, or discard a rejected session and start again.
3. Select **Review recipe** when ready. Check the exact prompt, literal lines, field boundaries and validators. Choose **Approve recipe** to activate it, or close the review to defer. Approved recipes show their group, project IDs and revision.

For a browser regression run with Playwright and Chromium installed, use `TS_BROWSER_TEST=1 cargo test --all-features --test extraction_routing binary_reads`. Set `TEST_CHROMIUM` for a custom browser executable. The browser suite also visits every admin page at desktop and phone widths. Set `TEST_MOBILE=1` to exercise admin controls at phone width and `TEST_SCREENSHOTS` to a temporary directory for visual review. Pricing refresh uses the configured public pricing source. Update installation is simulated. The test starts a temporary binary and mock provider. Playwright is only used by this optional test.

## Start learning through the API

Replace the example project and group with your existing names. The admin API accepts these commands over loopback or HTTPS.

```sh
learning() {
  curl --fail-with-body -sS http://127.0.0.1:8000/admin/extraction/learning \
    -H "Authorization: Bearer $TS_ADMIN_KEY" --json "$1"
}
learning '{"action":"start","project":"inventory","group":"inventory-extract-v1"}'
```

The server checks that the project can use the group at opt-in and again at live approval. The first usable response selects the exact system prompt. The compiler learns from three distinct requests with flat JSON string results. It checks every extracted value against its source and compares the draft with five more distinct matching inputs. Other templates abstain. A conflicting prediction rejects the candidate. Repeated inputs cannot satisfy the threshold. Sampling is best effort under contention, with up to eight in-flight observations per session. The candidate freezes after five distinct verification matches. Later responses cannot change the reviewed evidence. All requests still use normal inference and accounting, including while ready. Learning adds no provider calls.

## Review and approve once

```sh
report=$(learning '{"action":"status","group":"inventory-extract-v1"}')
printf '%s\n' "$report" | jq .
```

Check the prompt, literal lines, field names and validators. The report counts sampled agreements with a model, which can itself be wrong. Five agreements are a minimum review threshold, not an accuracy guarantee. Only a ready report contains an approval. After review, submit that exact approval once. The shell example uses jq to extract it.

```sh
approval=$(printf '%s\n' "$report" | jq -ce '.approval // error("not ready")') &&
  curl --fail-with-body -X PUT http://127.0.0.1:8000/admin/config \
    -H "Authorization: Bearer $TS_ADMIN_KEY" --json "$approval"
```

Approval activates the reviewed template for that project and group and persists across restarts. A changed prompt or unsupported document uses normal model routing. To discard a pending or rejected session, run `learning '{"action":"cancel","group":"inventory-extract-v1"}'`. Start again to learn a new candidate. See rollback below for approved routes.

Learning sessions live in one process for up to 30 minutes, with at most 16 active groups. Restart clears pending sessions. Training bodies are dropped after inference of the template, cancellation, rejection or expiry. Pending state is never written to disk by the learner. The system prompt and fixed document text are visible to the reviewing administrator and enter configuration and snapshots on approval. Choose workflows with non-sensitive prompts and boilerplate. Treat the project’s callers as trusted sources of training traffic.

## Optional offline workflow

Use this for repeated, fixed-layout documents. The compiler learns the output keys and literal boundaries from labelled examples. It runs offline. The proxy only uses a recipe after an authenticated administrator approves it.

### Compile locally

Use an existing project and ordinary, enabled model group that supports JSON fallback. Supply the exact system message your application already sends. Here the project is `inventory` and the group is `inventory-extract-v1`.

```sh
tokenscavenger extraction compile \
  --project inventory --group inventory-extract-v1 \
  --instruction 'Extract item, units and due as JSON strings.' \
  --examples examples/inventory/training.json \
  --holdout examples/inventory/holdout.json > approval.json
```

For boarding passes, use the same command with `--project flights --group flights`, the instruction `Return flight and seat as JSON strings.` and both files from `examples/flights/`.

Each file is a JSON array of objects with an input string and an expected object of strings. Use null for an entire expected abstention. Supply at least two training hits with variation in every field. Reserve distinct examples for validation, including a hit and an abstention. Each file supports 64 cases and 128 KiB. Normalized duplicate inputs or mismatches fail without emitting an approval.

Read the stderr report and inspect approval.json. The inventory holdout has two hits and four abstentions. Flights has one of each. Hits count potential avoided calls on these synthetic samples. They do not estimate production accuracy. The payload includes the prompt and fixed text, which become operator configuration and may appear in snapshots. Use non-sensitive templates and keep credentials out of examples.

### Approve the offline draft

Submit the reviewed file to the authenticated admin endpoint over loopback or HTTPS.

```sh
curl --fail-with-body -X PUT http://127.0.0.1:8000/admin/config \
  -H "Authorization: Bearer $TS_ADMIN_KEY" --json @approval.json
```

Approval adds one project binding per group. Existing groups and globally disabled configurations with saved routes reject additive approvals. The digest covers the exact recipe including its prompt. The admin API trusts the operator to review the report. The digest checks integrity, not the quality of labels.

## Run and roll back

```sh
curl --fail-with-body http://127.0.0.1:8000/v1/chat/completions \
  -H "Authorization: Bearer $TS_PROJECT_KEY" --json '{
    "model":"inventory-extract-v1",
    "messages":[
      {"role":"system","content":"Extract item, units and due as JSON strings."},
      {"role":"user","content":"Warehouse Alert v1\nItem: Pens\nUnits: 42\nDue: 2027-01-20"}
    ],
    "temperature":0,"response_format":{"type":"json_object"}
  }'
```

The assistant content is a JSON string. Local hits count toward request limits and use zero provider tokens. Prompt changes, extra options, tools, streaming, unsupported formats and template misses follow ordinary model policy. Validate model responses in the caller. Admin route preview accepts `extraction_input` for a recipe-only check.

The grammar requires a fixed header and one labelled line per field, up to 32 lines and 32 KiB of input. Keys accept 1–64 ASCII letters, digits, underscores or hyphens. Values are nonempty strings up to 512 bytes. Digits and ISO calendar dates are inferred when all training values fit. Other text receives no semantic validation. A changed value with the same shape may still match. The serialized result is capped at 4096 bytes. Nested outputs, arbitrary prose and JSON Schema requests are outside this version.

To disable and clear all recipes, PUT `{"routing":{"extraction":{"enabled":false,"routes":{}}}}` to the same admin endpoint. Only administrators can read recipe configuration, replace routes or roll back a configuration containing recipes. For selective removal retain the other routes in that replacement. Recompile older pilot recipes with their exact prompt before enabling them.

Advanced users can run `extraction check` on a standalone recipe and holdout. Optional `extraction propose` sends examples only with `--send` and a synthesis key. Its draft requires separate review of the instruction and validation. Neither command activates a route.

Run `cargo test --all-features --test extraction_routing` for the real binary, temporary SQLite database and mock provider checks.
