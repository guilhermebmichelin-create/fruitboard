-- Phase 7 export enumeration (issue #503): device-local audio export candidate
-- and location storage with source identity/fingerprint, hardlink ambiguity,
-- and reversible presence. No syncable media path fields are added.
--
-- Numbered 020: live origin/main held 001-019 and no open PR claimed a
-- migration when this slice was prepared (open PRs #499-#502 touched no
-- migration). This entry stays last positionally after 019.

CREATE TABLE exported_audio (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    display_filename TEXT NOT NULL CHECK (
        length(display_filename) > 0 AND length(display_filename) <= 255
    ),
    format TEXT NOT NULL CHECK (format IN ('wav', 'mp3', 'flac')),
    byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
    modified_at_ns INTEGER NOT NULL,
    duration_ms INTEGER CHECK (duration_ms IS NULL OR duration_ms >= 0),
    sample_rate_hz INTEGER CHECK (sample_rate_hz IS NULL OR sample_rate_hz > 0),
    channels INTEGER CHECK (channels IS NULL OR channels > 0),
    content_hash TEXT CHECK (
        content_hash IS NULL
        OR (
            length(content_hash) = 64
            AND content_hash NOT GLOB '*[^0-9a-f]*'
        )
    ),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms > 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms > 0)
) STRICT;

CREATE TABLE export_location (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    exported_audio_id TEXT NOT NULL REFERENCES exported_audio(id),
    scan_root_id TEXT REFERENCES scan_root(id) ON DELETE SET NULL,
    detached_scan_root_id TEXT,
    locator TEXT NOT NULL CHECK (
        length(locator) > 0 AND length(locator) <= 32768
    ),
    locator_key TEXT NOT NULL CHECK (
        length(locator_key) > 0 AND length(locator_key) <= 32768
    ),
    byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
    modified_at_ns INTEGER NOT NULL,
    identity_volume_serial TEXT NOT NULL CHECK (
        length(identity_volume_serial) BETWEEN 1 AND 20
        AND identity_volume_serial NOT GLOB '*[^0-9]*'
        AND (
            length(identity_volume_serial) = 1
            OR substr(identity_volume_serial, 1, 1) <> '0'
        )
    ),
    identity_file_id TEXT NOT NULL CHECK (
        length(identity_file_id) BETWEEN 1 AND 39
        AND identity_file_id NOT GLOB '*[^0-9]*'
        AND (
            length(identity_file_id) = 1
            OR substr(identity_file_id, 1, 1) <> '0'
        )
    ),
    hardlink_count INTEGER CHECK (hardlink_count IS NULL OR hardlink_count >= 1),
    ambiguous_hardlink INTEGER NOT NULL CHECK (ambiguous_hardlink IN (0, 1)),
    presence TEXT NOT NULL DEFAULT 'present' CHECK (
        presence IN ('present', 'missing', 'offline', 'permission_denied')
    ),
    last_seen_enumeration_id TEXT CHECK (
        last_seen_enumeration_id IS NULL
        OR length(last_seen_enumeration_id) > 0
    ),
    last_seen_at_ms INTEGER CHECK (
        last_seen_at_ms IS NULL OR last_seen_at_ms > 0
    ),
    retired_at_ms INTEGER CHECK (retired_at_ms IS NULL OR retired_at_ms > 0),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms > 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms > 0),
    CHECK (
        (scan_root_id IS NOT NULL AND detached_scan_root_id IS NULL)
        OR (scan_root_id IS NULL AND detached_scan_root_id IS NOT NULL)
    ),
    CHECK (
        (hardlink_count IS NULL AND ambiguous_hardlink = 1)
        OR (hardlink_count = 1 AND ambiguous_hardlink = 0)
        OR (hardlink_count > 1 AND ambiguous_hardlink = 1)
    )
) STRICT;

-- One active location per root and boundary-owned locator key. Retired rows
-- preserve replacement history after a changed identity/fingerprint.
CREATE UNIQUE INDEX export_location_active_locator
    ON export_location (scan_root_id, locator_key COLLATE BINARY)
    WHERE scan_root_id IS NOT NULL AND retired_at_ms IS NULL;

CREATE INDEX export_location_root_presence
    ON export_location (scan_root_id, presence, locator_key COLLATE BINARY)
    WHERE retired_at_ms IS NULL;

CREATE INDEX export_location_exported_audio
    ON export_location (exported_audio_id);

CREATE INDEX export_location_encoded_identity
    ON export_location (identity_volume_serial, identity_file_id);
