-- Phase 4: admin MFA secret storage, password reset tokens, login rate limiting.
PRAGMA foreign_keys = ON;

ALTER TABLE admin_users ADD COLUMN mfa_secret TEXT;

CREATE TABLE password_reset_tokens (
    id TEXT PRIMARY KEY NOT NULL,
    admin_user_id TEXT NOT NULL REFERENCES admin_users(id),
    token_hash TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    used_at TEXT,
    created_at TEXT NOT NULL,
    UNIQUE (token_hash)
);

CREATE INDEX idx_password_reset_tokens_user ON password_reset_tokens(admin_user_id);

CREATE TABLE login_attempts (
    id TEXT PRIMARY KEY NOT NULL,
    email TEXT NOT NULL COLLATE NOCASE,
    ip_metadata TEXT,
    success INTEGER NOT NULL CHECK (success IN (0, 1)),
    created_at TEXT NOT NULL
);

CREATE INDEX idx_login_attempts_email_created ON login_attempts(email, created_at);
