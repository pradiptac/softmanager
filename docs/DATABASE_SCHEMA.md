# Database schema

Phase 2 implements the full D1 schema. Until then:

- Migrations live in [`database/migrations/`](../database/migrations/).
- `0001_poc_kv.sql` is a Phase 0 feasibility table only (`poc_kv`).
- Foreign keys, indexes, and entity tables arrive in Phase 2.

Convention: UTC timestamps as ISO 8601 text (or documented epoch integers — Phase 2 will pick one and stick to it). Prefer opaque UUID string identifiers.
