-- sdkwork:migration
-- id: 0004_log_request_organization
-- engine: postgres
-- module: sdkwork-log
-- purpose: Bind request log rows to the server-resolved organization scope.
--   Existing tenant-level rows backfill to the sentinel '0'.
-- reversible: true
-- rollback: down-migration (drops the organization column and index)
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE log_request
    ADD COLUMN IF NOT EXISTS organization_id TEXT NOT NULL DEFAULT '0';
UPDATE log_request SET organization_id = '0' WHERE organization_id IS NULL OR organization_id = '';
CREATE INDEX IF NOT EXISTS idx_log_request_tenant_org
    ON log_request (tenant_id, organization_id);

COMMIT;
