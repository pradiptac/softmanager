-- Phase 7: rate-limit failed client activation attempts (untrusted device metadata).
CREATE TABLE IF NOT EXISTS activation_attempts (
    id TEXT PRIMARY KEY NOT NULL,
    fingerprint_hash TEXT NOT NULL,
    success INTEGER NOT NULL CHECK (success IN (0, 1)),
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_activation_attempts_fp_created
    ON activation_attempts(fingerprint_hash, created_at);
