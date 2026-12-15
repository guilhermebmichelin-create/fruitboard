-- Phase 7 export matcher suggestion storage (issue #504).
--
-- Device-local associations between a stored project file and an enumerated
-- export candidate. Suggestions carry explicit score, algorithm/rule version,
-- and bounded text evidence; manual confirmed/rejected decisions are
-- authoritative and are never written by matcher recomputation. No syncable
-- media path fields are added. The future sync projection is code-level only
-- (decision identity/state metadata; no paths, audio, tokens, or raw evidence).
--
-- Numbered 021: live origin/main held 001-020 after #510 and no open PR
-- claimed a migration when this slice was prepared on 2026-12-15 (open PRs
-- #511-#514 touched no migration). It stays last positionally after 020.

CREATE TABLE export_association (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    project_file_id TEXT NOT NULL REFERENCES project_file(id),
    exported_audio_id TEXT NOT NULL REFERENCES exported_audio(id),
    state TEXT NOT NULL CHECK (state IN ('suggested', 'confirmed', 'rejected')),
    score INTEGER NOT NULL CHECK (score BETWEEN 0 AND 100),
    algorithm_version TEXT NOT NULL CHECK (
        length(algorithm_version) BETWEEN 1 AND 64
        AND algorithm_version NOT GLOB '*[^A-Za-z0-9._-]*'
    ),
    evidence_json TEXT NOT NULL CHECK (
        json_valid(evidence_json)
        AND length(CAST(evidence_json AS BLOB)) <= 4096
    ),
    manual_override_at_ms INTEGER CHECK (
        manual_override_at_ms IS NULL OR manual_override_at_ms > 0
    ),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms > 0),
    updated_at_ms INTEGER NOT NULL CHECK (updated_at_ms >= created_at_ms),
    CHECK (
        (state = 'suggested' AND manual_override_at_ms IS NULL)
        OR (
            state IN ('confirmed', 'rejected')
            AND manual_override_at_ms IS NOT NULL
        )
    )
) STRICT;

-- One authoritative state per project/export pair. Rejection memory survives
-- rescans and algorithm-version changes because a manual row is never replaced
-- by a new suggestion row for the same pair.
CREATE UNIQUE INDEX export_association_pair
    ON export_association (project_file_id, exported_audio_id);

CREATE INDEX export_association_exported_audio
    ON export_association (exported_audio_id);

CREATE INDEX export_association_state_order
    ON export_association (state, updated_at_ms, id COLLATE BINARY);

CREATE INDEX export_association_project_order
    ON export_association (project_file_id, id COLLATE BINARY);
