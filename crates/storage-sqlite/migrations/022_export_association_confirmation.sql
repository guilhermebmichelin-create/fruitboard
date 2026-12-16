-- Phase 7 export association confirmation and authoritative manual override
-- (issue #505).
--
-- Extends the suggestion-only association schema from migration 021 with
-- explicit manual decision provenance, immutable decision history, and
-- replacement lineage for changed export identity/fingerprint. No path,
-- locator, filename, audio content, token, or raw evidence field is added to
-- the future sync decision projection; all new fields remain device-local.
--
-- Numbered 022: live origin/main held 001-021 after #515 and no open PR
-- claimed a migration when this slice was prepared on 2026-12-15 (open PRs
-- #516-#521 touched no migration). It stays last positionally after 021.

ALTER TABLE export_association ADD COLUMN origin TEXT NOT NULL DEFAULT 'suggestion'
    CHECK (origin IN (
        'suggestion',
        'manual_association',
        'replacement_reconfirmation'
    ));

ALTER TABLE export_association ADD COLUMN manual_provenance_json TEXT CHECK (
    manual_provenance_json IS NULL
    OR (
        json_valid(manual_provenance_json)
        AND length(CAST(manual_provenance_json AS BLOB)) <= 4096
    )
);

ALTER TABLE export_association ADD COLUMN replaces_association_id TEXT
    CHECK (
        replaces_association_id IS NULL
        OR (
            length(replaces_association_id) BETWEEN 1 AND 128
            AND replaces_association_id NOT GLOB '*[^A-Za-z0-9_-]*'
        )
    );

-- Backfill deterministic provenance for any legacy manual rows written before
-- this migration (production had no manual writer in #504; tests and upgraded
-- fixtures may contain direct rows).
UPDATE export_association
SET manual_provenance_json = json_object(
        'provenanceVersion', 1,
        'source', 'explicit_user_action',
        'action', CASE WHEN state = 'confirmed' THEN 'confirm' ELSE 'reject' END,
        'decisionState', state,
        'previousState', 'suggested',
        'decidedAtMs', manual_override_at_ms
    )
WHERE state IN ('confirmed', 'rejected');

CREATE INDEX export_association_project_state_order
    ON export_association (project_file_id, state, id COLLATE BINARY);

CREATE INDEX export_association_replaces
    ON export_association (replaces_association_id)
    WHERE replaces_association_id IS NOT NULL;

-- Immutable manual decision history. A repeated identical decision is an
-- idempotent no-op; overriding a decision appends the next revision inside the
-- same short transaction as the association row update.
CREATE TABLE export_association_decision (
    association_id TEXT NOT NULL REFERENCES export_association(id) ON DELETE CASCADE,
    revision INTEGER NOT NULL CHECK (revision > 0),
    action TEXT NOT NULL CHECK (action IN (
        'confirm',
        'reject',
        'manual_associate',
        'replacement_reconfirm'
    )),
    previous_state TEXT CHECK (
        previous_state IS NULL
        OR previous_state IN ('suggested', 'confirmed', 'rejected')
    ),
    previous_origin TEXT CHECK (
        previous_origin IS NULL
        OR previous_origin IN (
            'suggestion',
            'manual_association',
            'replacement_reconfirmation'
        )
    ),
    previous_score INTEGER CHECK (
        previous_score IS NULL OR previous_score BETWEEN 0 AND 100
    ),
    previous_algorithm_version TEXT CHECK (
        previous_algorithm_version IS NULL
        OR (
            length(previous_algorithm_version) BETWEEN 1 AND 64
            AND previous_algorithm_version NOT GLOB '*[^A-Za-z0-9._-]*'
        )
    ),
    previous_evidence_sha256 TEXT CHECK (
        previous_evidence_sha256 IS NULL
        OR (
            length(previous_evidence_sha256) = 64
            AND previous_evidence_sha256 NOT GLOB '*[^0-9a-f]*'
        )
    ),
    decided_at_ms INTEGER NOT NULL CHECK (decided_at_ms > 0),
    provenance_json TEXT NOT NULL CHECK (
        json_valid(provenance_json)
        AND length(CAST(provenance_json AS BLOB)) <= 4096
    ),
    PRIMARY KEY (association_id, revision)
) STRICT;

-- Replacement lineage recorded when enumeration retires an old active location
-- and inserts a new asset at the same root locator with a changed
-- identity/fingerprint. Historical assets, locations, and associations stay
-- intact; fingerprints are path-free SHA-256 digests of the stored source
-- identity/size/mtime tuple.
CREATE TABLE export_replacement (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    previous_exported_audio_id TEXT NOT NULL REFERENCES exported_audio(id),
    replacement_exported_audio_id TEXT NOT NULL UNIQUE REFERENCES exported_audio(id),
    previous_location_id TEXT NOT NULL REFERENCES export_location(id),
    replacement_location_id TEXT NOT NULL UNIQUE REFERENCES export_location(id),
    previous_fingerprint TEXT NOT NULL CHECK (
        length(previous_fingerprint) = 64
        AND previous_fingerprint NOT GLOB '*[^0-9a-f]*'
    ),
    replacement_fingerprint TEXT NOT NULL CHECK (
        length(replacement_fingerprint) = 64
        AND replacement_fingerprint NOT GLOB '*[^0-9a-f]*'
    ),
    identity_changed INTEGER NOT NULL CHECK (identity_changed IN (0, 1)),
    detected_at_ms INTEGER NOT NULL CHECK (detected_at_ms > 0),
    UNIQUE (previous_exported_audio_id, replacement_exported_audio_id)
) STRICT;

CREATE INDEX export_replacement_previous
    ON export_replacement (previous_exported_audio_id, detected_at_ms, id COLLATE BINARY);
