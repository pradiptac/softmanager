-- Phase 0 proof-of-concept table only. Full schema lands in Phase 2.
CREATE TABLE IF NOT EXISTS poc_kv (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
