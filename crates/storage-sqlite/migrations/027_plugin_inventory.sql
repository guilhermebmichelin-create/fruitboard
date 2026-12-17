-- PP-4 Slice 4 (plugin explorer MVP): device-local installed-plugin inventory
-- storage, complete-refresh generations, declared classes, and bounded
-- path-free query indexes. This schema is additive and device-local only: it
-- is excluded from sync projections, never stores binary content or hashes,
-- and never links inventory rows to saved FLP references.
--
-- Numbered 027: when this slice was prepared on 2026-12-17, live origin/main
-- held migrations 001-024, open PR #567 held 025, and open PR #566 held 026.
-- The file is therefore numbered 027 and stays last positionally after 024.
-- Those open PRs will renumber their ledger positions when they land; this
-- migration must never take 025 or 026.

CREATE TABLE plugin_inventory_state (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    generation INTEGER NOT NULL CHECK (generation >= 0)
) STRICT;

INSERT INTO plugin_inventory_state (singleton, generation) VALUES (1, 0);

CREATE TABLE plugin_inventory_root (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    source_kind TEXT NOT NULL CHECK (
        source_kind IN (
            'vst3-standard',
            'vst2-standard',
            'vst2-registry',
            'clap-standard',
            'clap-path-env',
            'fl-studio-registry',
            'user-folder'
        )
    ),
    path TEXT NOT NULL CHECK (length(path) BETWEEN 1 AND 4096),
    display_label TEXT NOT NULL CHECK (
        length(display_label) BETWEEN 1 AND 256
    ),
    directory_volume_serial TEXT CHECK (
        directory_volume_serial IS NULL
        OR (
            length(directory_volume_serial) BETWEEN 1 AND 20
            AND directory_volume_serial NOT GLOB '*[^0-9]*'
            AND (
                length(directory_volume_serial) = 1
                OR substr(directory_volume_serial, 1, 1) <> '0'
            )
        )
    ),
    directory_file_id TEXT CHECK (
        directory_file_id IS NULL
        OR (
            length(directory_file_id) BETWEEN 1 AND 20
            AND directory_file_id NOT GLOB '*[^0-9]*'
            AND (
                length(directory_file_id) = 1
                OR substr(directory_file_id, 1, 1) <> '0'
            )
        )
    ),
    active INTEGER NOT NULL CHECK (active IN (0, 1)),
    last_outcome TEXT CHECK (
        last_outcome IS NULL
        OR last_outcome IN ('scanned', 'missing', 'deduplicated')
    ),
    CHECK (
        (directory_volume_serial IS NULL) = (directory_file_id IS NULL)
    ),
    CHECK (
        (last_outcome IS NULL AND directory_volume_serial IS NULL)
        OR (last_outcome = 'missing' AND directory_volume_serial IS NULL)
        OR (
            last_outcome IN ('scanned', 'deduplicated')
            AND directory_volume_serial IS NOT NULL
        )
    ),
    CHECK (source_kind <> 'user-folder' OR active = 1)
) STRICT;

CREATE UNIQUE INDEX plugin_inventory_root_source_path
    ON plugin_inventory_root (source_kind, path);

CREATE INDEX plugin_inventory_root_source_order
    ON plugin_inventory_root (source_kind, id);

CREATE TABLE plugin_inventory_refresh (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    generation INTEGER NOT NULL CHECK (generation >= 0),
    outcome TEXT NOT NULL CHECK (
        outcome IN ('complete', 'partial', 'limited', 'cancelled', 'failed')
    ),
    reason_code TEXT CHECK (
        reason_code IS NULL
        OR reason_code IN (
            'access_denied',
            'offline_or_recall',
            'reparse_point',
            'cycle_detected',
            'unreadable',
            'replaced',
            'missing_root',
            'invalid_root_path',
            'invalid_entry_name',
            'root_limit',
            'depth_limit',
            'entry_limit',
            'artifact_limit',
            'path_limit',
            'time_limit',
            'cancelled',
            'invalid_budget'
        )
    ),
    started_at_ms INTEGER NOT NULL CHECK (started_at_ms >= 0),
    completed_at_ms INTEGER NOT NULL CHECK (
        completed_at_ms >= started_at_ms
    ),
    roots_seen INTEGER NOT NULL CHECK (roots_seen >= 0),
    roots_scanned INTEGER NOT NULL CHECK (roots_scanned >= 0),
    roots_missing INTEGER NOT NULL CHECK (roots_missing >= 0),
    roots_deduplicated INTEGER NOT NULL CHECK (roots_deduplicated >= 0),
    visited_entries INTEGER NOT NULL CHECK (visited_entries >= 0),
    candidate_artifacts INTEGER NOT NULL CHECK (candidate_artifacts >= 0),
    declared_classes INTEGER NOT NULL CHECK (declared_classes >= 0),
    total_path_utf16 INTEGER NOT NULL CHECK (total_path_utf16 >= 0),
    elapsed_ms INTEGER NOT NULL CHECK (elapsed_ms >= 0),
    budget_exceeded INTEGER NOT NULL CHECK (budget_exceeded IN (0, 1)),
    inventory_version INTEGER NOT NULL CHECK (inventory_version = 1),
    normalization_version INTEGER NOT NULL CHECK (
        normalization_version = 1
    ),
    CHECK (
        (
            outcome = 'complete'
            AND reason_code IS NULL
            AND budget_exceeded = 0
        )
        OR (
            outcome <> 'complete'
            AND reason_code IS NOT NULL
            AND budget_exceeded = (
                reason_code IN (
                    'root_limit',
                    'depth_limit',
                    'entry_limit',
                    'artifact_limit',
                    'path_limit',
                    'time_limit'
                )
            )
        )
    )
) STRICT;

CREATE UNIQUE INDEX plugin_inventory_refresh_complete_generation
    ON plugin_inventory_refresh (generation)
    WHERE outcome = 'complete';

CREATE INDEX plugin_inventory_refresh_latest
    ON plugin_inventory_refresh (
        generation DESC,
        completed_at_ms DESC,
        id DESC
    );

CREATE TABLE plugin_inventory_artifact (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    root_id TEXT NOT NULL
        REFERENCES plugin_inventory_root(id) ON DELETE CASCADE,
    format TEXT NOT NULL CHECK (format IN ('vst2', 'vst3', 'clap')),
    artifact_kind TEXT NOT NULL CHECK (
        artifact_kind IN ('file', 'bundle')
    ),
    display_label TEXT NOT NULL CHECK (
        length(display_label) BETWEEN 1 AND 256
    ),
    relative_path TEXT NOT NULL CHECK (
        length(relative_path) BETWEEN 1 AND 4096
    ),
    identity_volume_serial TEXT NOT NULL CHECK (
        length(identity_volume_serial) BETWEEN 1 AND 20
        AND identity_volume_serial NOT GLOB '*[^0-9]*'
        AND (
            length(identity_volume_serial) = 1
            OR substr(identity_volume_serial, 1, 1) <> '0'
        )
    ),
    identity_file_id TEXT NOT NULL CHECK (
        length(identity_file_id) BETWEEN 1 AND 20
        AND identity_file_id NOT GLOB '*[^0-9]*'
        AND (
            length(identity_file_id) = 1
            OR substr(identity_file_id, 1, 1) <> '0'
        )
    ),
    byte_size INTEGER NOT NULL CHECK (byte_size >= 0),
    modified_at_ns INTEGER NOT NULL,
    verification TEXT NOT NULL CHECK (
        verification IN ('metadata_backed', 'filename_only')
    ),
    metadata_status TEXT NOT NULL CHECK (
        metadata_status IN (
            'not_applicable',
            'valid',
            'absent',
            'malformed',
            'oversized',
            'changed',
            'unreadable'
        )
    ),
    presence TEXT NOT NULL CHECK (presence IN ('present', 'missing')),
    first_seen_generation INTEGER NOT NULL CHECK (first_seen_generation > 0),
    last_seen_generation INTEGER NOT NULL CHECK (last_seen_generation > 0),
    CHECK (last_seen_generation >= first_seen_generation),
    CHECK (
        (
            verification = 'metadata_backed'
            AND format = 'vst3'
            AND metadata_status = 'valid'
        )
        OR (
            verification = 'filename_only'
            AND NOT (format = 'vst3' AND metadata_status = 'valid')
        )
    ),
    CHECK (
        (
            format = 'vst3'
            AND metadata_status IN (
                'valid',
                'absent',
                'malformed',
                'oversized',
                'changed',
                'unreadable'
            )
        )
        OR (
            format IN ('vst2', 'clap')
            AND metadata_status = 'not_applicable'
        )
    )
) STRICT;

CREATE UNIQUE INDEX plugin_inventory_artifact_root_identity
    ON plugin_inventory_artifact (
        root_id,
        identity_volume_serial,
        identity_file_id
    );

CREATE INDEX plugin_inventory_artifact_page_presence
    ON plugin_inventory_artifact (presence, format, id);

CREATE INDEX plugin_inventory_artifact_page_format
    ON plugin_inventory_artifact (format, presence, id);

CREATE INDEX plugin_inventory_artifact_root_presence
    ON plugin_inventory_artifact (root_id, presence);

CREATE TABLE plugin_inventory_class (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    artifact_id TEXT NOT NULL
        REFERENCES plugin_inventory_artifact(id) ON DELETE CASCADE,
    format TEXT NOT NULL CHECK (format = 'vst3'),
    canonical_uid TEXT NOT NULL CHECK (
        length(canonical_uid) = 37
        AND substr(canonical_uid, 1, 5) = 'vst3:'
        AND substr(canonical_uid, 6) NOT GLOB '*[^0-9A-F]*'
    ),
    display_name TEXT CHECK (
        display_name IS NULL OR length(display_name) <= 256
    ),
    vendor TEXT CHECK (vendor IS NULL OR length(vendor) <= 256),
    version TEXT CHECK (version IS NULL OR length(version) <= 256),
    category TEXT NOT NULL CHECK (length(category) <= 256),
    sub_categories_json TEXT NOT NULL CHECK (
        length(sub_categories_json) <= 131072
    ),
    kind TEXT NOT NULL CHECK (kind IN ('instrument', 'effect', 'unknown')),
    metadata_source TEXT NOT NULL CHECK (
        metadata_source IN ('resources', 'legacy')
    ),
    inventory_version INTEGER NOT NULL CHECK (inventory_version = 1),
    normalization_version INTEGER NOT NULL CHECK (
        normalization_version = 1
    )
) STRICT;

CREATE UNIQUE INDEX plugin_inventory_class_artifact_uid
    ON plugin_inventory_class (artifact_id, canonical_uid);

CREATE INDEX plugin_inventory_class_uid_artifact
    ON plugin_inventory_class (canonical_uid, artifact_id);
