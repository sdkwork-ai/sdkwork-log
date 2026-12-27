CREATE TABLE IF NOT EXISTS log_request_payload (
    request_log_id TEXT PRIMARY KEY NOT NULL,
    request_body TEXT,
    response_body TEXT,
    created_at BIGINT NOT NULL DEFAULT 0
);
