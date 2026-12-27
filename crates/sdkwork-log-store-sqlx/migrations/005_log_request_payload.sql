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
WHERE request_body IS NOT NULL OR response_body IS NOT NULL;
