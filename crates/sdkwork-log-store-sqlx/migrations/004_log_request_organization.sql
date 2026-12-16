ALTER TABLE log_request ADD COLUMN organization_id TEXT NOT NULL DEFAULT '0';
CREATE INDEX IF NOT EXISTS idx_log_request_tenant_org ON log_request (tenant_id, organization_id);
