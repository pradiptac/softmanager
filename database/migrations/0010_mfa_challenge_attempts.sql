-- Rate-limit MFA verify attempts per challenge (Phase security audit).
ALTER TABLE mfa_challenges ADD COLUMN failed_attempts INTEGER NOT NULL DEFAULT 0;
