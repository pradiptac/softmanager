-- License control: user seats, grace, concurrent sessions, activation user id.

ALTER TABLE licenses ADD COLUMN user_limit INTEGER;
ALTER TABLE licenses ADD COLUMN grace_days INTEGER;
ALTER TABLE license_plans ADD COLUMN grace_days INTEGER;
ALTER TABLE license_activations ADD COLUMN user_id TEXT;

CREATE INDEX IF NOT EXISTS idx_license_activations_user
    ON license_activations(license_id, user_id);

CREATE TABLE license_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    license_id TEXT NOT NULL REFERENCES licenses(id),
    activation_id TEXT REFERENCES license_activations(id),
    device_id TEXT NOT NULL,
    user_id TEXT,
    last_heartbeat_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX idx_license_sessions_license ON license_sessions(license_id);
CREATE INDEX idx_license_sessions_expires ON license_sessions(expires_at);
