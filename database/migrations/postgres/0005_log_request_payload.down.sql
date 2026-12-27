-- sdkwork:migration
-- id: 0005_log_request_payload
-- engine: postgres
-- module: sdkwork-log
-- purpose: Drop the request-log payload side table added by the expand phase.
--   The legacy body columns on `log_request` remain and retain the
--   dual-written values.
-- reversible: true
-- rollback: up-migration
-- transactional: true
-- lock: access exclusive on log_request_payload
-- lock_timeout: 5s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS log_request_payload;

COMMIT;
