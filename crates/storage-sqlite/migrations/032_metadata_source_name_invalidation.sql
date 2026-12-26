-- Saved clip labels are snapshots of source content. Retire the current
-- pointer on a source rename or metadata change; immutable history remains
-- addressable by snapshot ID and can be read again after explicit recompute.
CREATE TRIGGER project_file_display_name_metadata_changed
AFTER UPDATE OF display_filename ON project_file
WHEN OLD.display_filename IS NOT NEW.display_filename
BEGIN
    UPDATE project_file
    SET metadata_revision = metadata_revision + 1,
        current_metadata_snapshot_id = NULL
    WHERE id = NEW.id;
END;

CREATE TRIGGER project_file_snapshot_invalidated
AFTER UPDATE OF byte_size, modified_at_ns ON project_file
WHEN OLD.byte_size IS NOT NEW.byte_size OR OLD.modified_at_ns IS NOT NEW.modified_at_ns
BEGIN
    UPDATE project_file SET current_metadata_snapshot_id = NULL WHERE id = NEW.id;
END;

CREATE TRIGGER file_location_snapshot_invalidated
AFTER UPDATE OF project_file_id, scan_root_id, detached_scan_root_id, locator_key,
    normalized_path, relative_path, byte_size, modified_at_ns,
    identity_volume_serial, identity_file_id, presence ON file_location
WHEN OLD.project_file_id IS NOT NEW.project_file_id
    OR OLD.scan_root_id IS NOT NEW.scan_root_id
    OR OLD.detached_scan_root_id IS NOT NEW.detached_scan_root_id
    OR OLD.locator_key IS NOT NEW.locator_key
    OR OLD.normalized_path IS NOT NEW.normalized_path
    OR OLD.relative_path IS NOT NEW.relative_path
    OR OLD.byte_size IS NOT NEW.byte_size
    OR OLD.modified_at_ns IS NOT NEW.modified_at_ns
    OR OLD.identity_volume_serial IS NOT NEW.identity_volume_serial
    OR OLD.identity_file_id IS NOT NEW.identity_file_id
    OR OLD.presence IS NOT NEW.presence
BEGIN
    -- Migration 010 did not fence normalized_path changes. Advance the
    -- location revision so an analysis captured before a rename cannot publish
    -- its old label after this path-only update.
    UPDATE file_location
    SET metadata_revision = metadata_revision + 1
    WHERE id = NEW.id
      AND OLD.normalized_path IS NOT NEW.normalized_path;

    UPDATE project_file
    SET current_metadata_snapshot_id = NULL
    WHERE current_metadata_snapshot_id IN (
        SELECT snapshot.id
        FROM metadata_snapshot AS snapshot
        WHERE snapshot.input_location_id = OLD.id
    );
END;

CREATE TRIGGER scan_root_snapshot_invalidated
AFTER UPDATE OF canonical_path, enabled, mode, configuration_revision ON scan_root
WHEN OLD.canonical_path IS NOT NEW.canonical_path
    OR OLD.enabled IS NOT NEW.enabled
    OR OLD.mode IS NOT NEW.mode
    OR OLD.configuration_revision IS NOT NEW.configuration_revision
BEGIN
    UPDATE project_file
    SET current_metadata_snapshot_id = NULL
    WHERE current_metadata_snapshot_id IN (
        SELECT snapshot.id
        FROM metadata_snapshot AS snapshot
        WHERE snapshot.input_root_id = OLD.id
    );
END;

-- A current pointer whose source fence already disagrees is stale on upgrade.
UPDATE project_file
SET current_metadata_snapshot_id = NULL
WHERE current_metadata_snapshot_id IS NOT NULL
  AND NOT EXISTS (
      SELECT 1
      FROM metadata_snapshot AS snapshot
      JOIN file_location AS location
        ON location.id = snapshot.input_location_id
      JOIN scan_root AS root
        ON root.id = snapshot.input_root_id
      WHERE snapshot.id = project_file.current_metadata_snapshot_id
        AND snapshot.project_file_id = project_file.id
        AND location.project_file_id = project_file.id
        AND location.scan_root_id = root.id
        AND root.enabled = 1
        AND root.mode = 'local_ntfs'
        AND location.presence = 'present'
        AND root.configuration_revision = snapshot.input_root_revision
        AND project_file.metadata_revision = snapshot.input_file_revision
        AND location.metadata_revision = snapshot.input_location_revision
        AND project_file.byte_size = snapshot.input_byte_size
        AND location.byte_size = snapshot.input_byte_size
        AND project_file.modified_at_ns = snapshot.input_modified_at_ns
        AND location.modified_at_ns = snapshot.input_modified_at_ns
  );
