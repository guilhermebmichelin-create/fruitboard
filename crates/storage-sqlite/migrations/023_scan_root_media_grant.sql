-- Phase 7 safe local media protocol (issue #506): explicit native
-- media-read authority (amendment A1).
--
-- A scan root records metadata-scan configuration only. Reading audio
-- *content* additionally requires this separate, explicit, device-local
-- grant row. Absence of a row means no media-read permission: roots created
-- before this migration (the existing-root upgrade path) keep scanning,
-- matching, and confirmation behavior unchanged, and only content reads
-- are refused until the owner grants explicitly. Disabling a root suspends
-- the grant's effect; removing the root cascades this row away. No path,
-- filename, locator, token, or audio field is added; playback sessions
-- remain ephemeral native state and are never persisted here.
--
-- Numbered 023: live origin/main held 001-022 after #522 and no open PR
-- claimed a migration when this slice was prepared. It stays last
-- positionally after 022.

CREATE TABLE scan_root_media_grant (
    scan_root_id TEXT PRIMARY KEY REFERENCES scan_root(id) ON DELETE CASCADE,
    granted_at_ms INTEGER NOT NULL CHECK (granted_at_ms > 0)
) STRICT;
