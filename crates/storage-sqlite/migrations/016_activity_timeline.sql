-- Semantic activity events and per-project timeline (Phase 5 item 8, v1 slice).
-- Follows DATA_MODEL.md "Activity and time": only meaningful user/history
-- events are stored here (board stage/progress changes and completed-scan
-- file transitions). Scanner diagnostics, watcher bursts, and technical
-- retries never create timeline entries; hints only schedule reconciliation
-- and only a completed publication may emit scan-derived events.
-- The table is keyed by project_file_id as the smallest honest identity the
-- shipped schema owns (the same interim convention as project_board_state);
-- it becomes the logical project_id when the Phase 4 entity exists.
-- Journal/tasks payloads are separate Phase 5 items and are not stored here.
-- Numbered 016: 013 landed via #471, 014 via #475, and 015 is claimed by
-- in-flight #480. Open PR #481 also claims 016; landing order decides the
-- final number and this file is not renumbered here.
CREATE TABLE activity_event (
    id TEXT PRIMARY KEY CHECK (length(id) > 0),
    project_file_id TEXT NOT NULL REFERENCES project_file(id) ON DELETE CASCADE,
    event_type TEXT NOT NULL CHECK (
        event_type IN (
            'discovered', 'scan_missing', 'scan_restored',
            'stage_changed', 'progress_changed'
        )
    ),
    occurred_at_ms INTEGER NOT NULL CHECK (occurred_at_ms > 0),
    actor TEXT NOT NULL CHECK (actor IN ('local_user', 'scanner')),
    payload_json TEXT NOT NULL CHECK (
        length(payload_json) > 0 AND length(payload_json) <= 4096
    ),
    source_entity_id TEXT CHECK (
        source_entity_id IS NULL OR length(source_entity_id) > 0
    ),
    dedupe_key TEXT UNIQUE CHECK (
        dedupe_key IS NULL OR length(dedupe_key) > 0
    )
) STRICT;

-- Per-project timeline reads page newest-first with a stable
-- (occurred_at_ms, id) keyset cursor.
CREATE INDEX activity_event_project_time
    ON activity_event (project_file_id, occurred_at_ms DESC, id DESC);
