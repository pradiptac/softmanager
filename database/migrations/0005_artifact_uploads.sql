-- Phase 10: pending R2 artifact upload sessions (server-generated object keys only).
CREATE TABLE IF NOT EXISTS artifact_uploads (
    id TEXT PRIMARY KEY NOT NULL,
    product_id TEXT NOT NULL REFERENCES products(id),
    object_key TEXT NOT NULL UNIQUE,
    file_name TEXT NOT NULL,
    content_type TEXT NOT NULL,
    expected_size INTEGER,
    expected_sha256 TEXT,
    actual_size INTEGER,
    actual_sha256 TEXT,
    status TEXT NOT NULL DEFAULT 'pending'
        CHECK (status IN (
            'pending',
            'uploaded',
            'verified',
            'failed',
            'expired',
            'orphaned'
        )),
    upload_token_hash TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    created_by_admin_id TEXT,
    error_message TEXT,
    created_at TEXT NOT NULL,
    completed_at TEXT
);

CREATE INDEX IF NOT EXISTS idx_artifact_uploads_status_expires
    ON artifact_uploads(status, expires_at);
CREATE INDEX IF NOT EXISTS idx_artifact_uploads_product
    ON artifact_uploads(product_id);
