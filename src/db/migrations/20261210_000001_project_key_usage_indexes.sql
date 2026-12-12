-- Bound key request and token window scans, including atomic compiled admission.
CREATE INDEX IF NOT EXISTS idx_request_log_key_received
    ON request_log(api_key_prefix, received_at);
CREATE INDEX IF NOT EXISTS idx_usage_events_key_timestamp
    ON usage_events(api_key_prefix, timestamp);
