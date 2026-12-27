-- `log_request.organization_id` is part of the fresh-install 001 schema and
-- carries the server-resolved organization login scope (`0` for a tenant-level
-- login, the verified organization id for an organization-level login).
-- PostgreSQL installations receive the same column through the reviewed
-- database/migrations/postgres/0004_log_request_organization migration.
-- The SQLite column and its tenant/organization index are ensured by
-- `connect_sqlite` after migrations so legacy local stores without the column
-- converge without a duplicate ADD COLUMN failure. This marker keeps the
-- historical migration ordinal for already-applied SQLite stores.
SELECT 1;
