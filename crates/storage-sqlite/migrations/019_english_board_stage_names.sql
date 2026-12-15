-- Rename legacy Portuguese built-in Board stage seeds to their English
-- defaults (stored-data follow-up to PR #488, which added the English Board
-- display helper keyed by built_in_key).
--
-- Numbered 019: origin/main held 001-018 through #488, and the open PRs
-- (#449, #446, #445) claimed no migration when this was added. This entry
-- stays last positionally after 018.
--
-- Only seeded rows whose stable built_in_key maps to an English default and
-- whose stored name still equals the exact legacy seed name are renamed.
-- Explicit user renames (any other stored name) and custom stages
-- (built_in_key IS NULL) are preserved verbatim. Re-running this UPDATE is
-- harmless because the English names no longer match the legacy names.
UPDATE workflow_stage
SET name = CASE built_in_key
    WHEN 'idea' THEN 'Idea'
    WHEN 'sketch' THEN 'Sketch'
    WHEN 'arrangement' THEN 'Arrangement'
    WHEN 'mix' THEN 'Mix'
    WHEN 'finished' THEN 'Finalized'
END
WHERE (built_in_key = 'idea' AND name = 'ideia')
   OR (built_in_key = 'sketch' AND name = 'esboço')
   OR (built_in_key = 'arrangement' AND name = 'arranjo')
   OR (built_in_key = 'mix' AND name = 'mix')
   OR (built_in_key = 'finished' AND name = 'finalizada');
