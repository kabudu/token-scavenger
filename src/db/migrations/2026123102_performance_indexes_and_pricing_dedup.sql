-- Performance optimization migration:
-- 1. Re-point any usage_events.pricing_model_id referencing duplicate active model_pricing rows
--    to the surviving MAX(id) row, deduplicate active rows, and enforce a partial UNIQUE index
--    so INSERT OR IGNORE prevents unbounded growth.
-- 2. Add missing composite/foreign-key indexes for hot routing, budget, trace, and discovery queries.

UPDATE usage_events
SET pricing_model_id = (
    SELECT MAX(mp2.id)
    FROM model_pricing mp1
    JOIN model_pricing mp2
      ON mp2.provider_id = mp1.provider_id
     AND mp2.model_id = mp1.model_id
     AND mp2.source_kind = mp1.source_kind
     AND mp2.effective_until IS NULL
    WHERE mp1.id = usage_events.pricing_model_id
      AND mp1.effective_until IS NULL
)
WHERE pricing_model_id IN (
    SELECT id FROM model_pricing WHERE effective_until IS NULL
);

DELETE FROM model_pricing
WHERE effective_until IS NULL
  AND id NOT IN (
      SELECT MAX(id)
      FROM model_pricing
      WHERE effective_until IS NULL
      GROUP BY provider_id, model_id, source_kind
  );

CREATE UNIQUE INDEX IF NOT EXISTS idx_model_pricing_active_unique
    ON model_pricing(provider_id, model_id, source_kind)
    WHERE effective_until IS NULL;

CREATE INDEX IF NOT EXISTS idx_usage_events_request_id
    ON usage_events(request_id);

CREATE INDEX IF NOT EXISTS idx_usage_events_provider_timestamp
    ON usage_events(provider_id, timestamp);

CREATE INDEX IF NOT EXISTS idx_request_log_provider_model_received
    ON request_log(selected_provider_id, selected_model_id, received_at);

CREATE INDEX IF NOT EXISTS idx_projects_org
    ON projects(organization_id)
    WHERE organization_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_projects_env
    ON projects(environment)
    WHERE environment IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_discovery_runs_provider_status
    ON discovery_runs(provider_id, status);
