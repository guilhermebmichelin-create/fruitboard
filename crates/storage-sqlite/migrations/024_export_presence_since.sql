-- Phase 7 unavailable-file recovery (issue #508): presence provenance for
-- audio exports.
--
-- `export_location.presence` already distinguishes present, missing,
-- offline, and permission_denied (migration 020), but nothing recorded
-- when the current presence value began, and no writer produced the
-- offline/permission_denied states. This migration adds that timestamp
-- so recovery transitions are honest and auditable: a completed
-- authoritative enumeration may stamp missing/present, a root-level
-- denied or unavailable outcome may stamp permission_denied/offline
-- (never missing), and partial/cancelled/stale runs stamp nothing.
-- Missing stays a reversible presence state, never a deletion
-- tombstone: exported_audio, export_association, and manual decision
-- rows are untouched by presence changes. No syncable media path field
-- is added; presence details remain device-local.
--
-- Numbered 024: live origin/main held 001-023 (023 is the max) and no
-- open PR held a migration when this slice was prepared. It stays last
-- positionally after 023.

ALTER TABLE export_location
    ADD COLUMN presence_since_at_ms INTEGER NOT NULL DEFAULT 0 CHECK (
        presence_since_at_ms >= 0
    );

UPDATE export_location SET presence_since_at_ms = updated_at_ms;
