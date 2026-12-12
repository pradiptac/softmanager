-- Phase 11: release publish policy columns (status CHECK remains draft/published/yanked/archived).
-- Application-level "validated" = draft with a non-null manifest_signature / validated_at.

ALTER TABLE releases ADD COLUMN requires_update_entitlement INTEGER NOT NULL DEFAULT 1;
ALTER TABLE releases ADD COLUMN validated_at TEXT;
