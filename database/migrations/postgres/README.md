# LOG database migrations

PostgreSQL GA migrations land here (`NNNN_*.up.sql` / `NNNN_*.down.sql`) after the
baseline is frozen. The current schema is fully described by
`../ddl/baseline/postgres/0001_log_baseline.sql`; embedded per-dialect migrations
live in `crates/sdkwork-log-store-sqlx/migrations/`.

Applied history:

- `0001_log_request_body.up.sql` — add redacted `request_body` / `response_body`
  capture columns (contract 1.1.0). Baseline DDL updated in lockstep.
- `0002_log_request_user_ip.up.sql` — add `user_name` (authenticated subject
  display-name snapshot) and masked / hashed client IP capture columns
  (`client_ip_hash`, `client_ip_masked`; raw IPs are never persisted per
  `DATABASE_SPEC.md` §18). Baseline DDL updated in lockstep (contract 1.2.0).
- `0005_log_request_payload.up.sql` — add the `log_request_payload` side table
  (tenant/organization scoped with the server-resolved login scope) and backfill
  existing redacted request/response bodies. List/aggregate queries
  keep scanning only the narrow `log_request` row; the single-row detail read
  joins the payload table. Legacy body columns remain during the dual-write
  compatibility window.

