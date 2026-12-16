-- sdkwork:migration
-- id: 0004_log_request_organization
-- engine: postgres
-- module: sdkwork-log
-- purpose: Drop the request-log organization scope column and index.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

DROP INDEX IF EXISTS idx_log_request_tenant_org;
ALTER TABLE log_request DROP COLUMN IF EXISTS organization_id;

COMMIT;
