-- Phase 12: short-lived download authorization tokens (Worker-mode fallback).
-- Clients never supply R2 object keys; tokens bind to release_file_id only.

CREATE TABLE IF NOT EXISTS download_tokens (
    id TEXT PRIMARY KEY NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    activation_id TEXT NOT NULL REFERENCES license_activations(id),
    release_file_id TEXT NOT NULL REFERENCES release_files(id),
    object_key TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_download_tokens_expires ON download_tokens(expires_at);
CREATE INDEX IF NOT EXISTS idx_download_tokens_activation ON download_tokens(activation_id);
