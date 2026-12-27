-- sdkwork:migration
-- id: 0005_log_request_payload
-- engine: postgres
-- module: sdkwork-log
-- purpose: Move the potentially large redacted request/response bodies out of
--   the hot request-log row into a 1:1 payload side table. List and status
--   aggregate queries keep scanning only the narrow `log_request` row; the
--   single-row detail read joins `log_request_payload`.
--   Expand phase only: create the side table and backfill existing bodies.
--   The legacy `log_request.request_body` / `response_body` columns stay in
--   place for dual-write compatibility and are dropped by a later reviewed
--   contract migration.
-- reversible: true
-- rollback: down-migration (drops the side table; legacy columns retain data)
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 120s
-- expected_table_size: log_request grows with request volume; bodies are
--   sparse (only routes that capture redacted bodies have values).
-- write_traffic_impact: one INSERT ... SELECT backfill scan of log_request;
--   new writes insert the side row only when a body is captured.
-- observability: compare `SELECT COUNT(*) FROM log_request_payload` with
--   `SELECT COUNT(*) FROM log_request WHERE request_body IS NOT NULL OR
--   response_body IS NOT NULL` after the backfill.

BEGIN;

CREATE TABLE IF NOT EXISTS log_request_payload (
    request_log_id TEXT PRIMARY KEY NOT NULL,
    tenant_id TEXT,
    organization_id TEXT NOT NULL DEFAULT '0',
    request_body TEXT,
    response_body TEXT,
    created_at BIGINT NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_log_request_payload_tenant_org
    ON log_request_payload (tenant_id, organization_id);

INSERT INTO log_request_payload
    (request_log_id, tenant_id, organization_id, request_body, response_body, created_at)
SELECT id, tenant_id, organization_id, request_body, response_body, created_at
FROM log_request
WHERE request_body IS NOT NULL OR response_body IS NOT NULL
ON CONFLICT (request_log_id) DO NOTHING;

COMMIT;
