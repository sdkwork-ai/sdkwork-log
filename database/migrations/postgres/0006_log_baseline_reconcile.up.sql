-- sdkwork:migration
-- id: 0006_log_baseline_reconcile
-- engine: postgres
-- module: log
-- purpose: Reconcile request-log keyset and scope indexes skipped by the consolidated baseline.
-- reversible: false
-- rollback: forward-fix (reconciles schema objects skipped by baseline coverage; removing them would restore the drifted schema)
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

--   The list orders by `(created_at DESC, id DESC)` and pages with a
--   `(created_at, id) < (cursor)` ROW comparison. The baseline index is on
--   `(created_at)` alone, which covers the order but not the seek tuple, and
--   the console also filters on status class, tenant, and API surface without
--   an index for any of them.
--   normal month for a mid-size install, so every index is a single sequential
--   build per table.
--   build. The log writer is a fire-and-forget middleware path, so schedule the
--   build during a low-traffic window.
--   `pg_stat_all_indexes` afterwards.

-- Replace the single-column sort index with the full seek tuple, so the keyset
-- ROW comparison is an index condition instead of a filter.
DROP INDEX IF EXISTS idx_log_request_created;
CREATE INDEX IF NOT EXISTS idx_log_request_created
    ON log_request (created_at, id);

-- Status-class and exact-code filtering, keeping the list order available.
CREATE INDEX IF NOT EXISTS idx_log_request_status_created
    ON log_request (status_code, created_at DESC, id DESC);

-- Tenant- and surface-scoped reads, which are the console's other common views.
CREATE INDEX IF NOT EXISTS idx_log_request_tenant_created
    ON log_request (tenant_id, created_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS idx_log_request_surface_created
    ON log_request (api_surface, created_at DESC, id DESC);

ANALYZE log_request;

COMMIT;
