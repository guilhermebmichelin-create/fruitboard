-- Owned release covers (releases follow-up step 7).
-- Numbered 038 because migration 037 is claimed by PR #837 (step 6,
-- release liner-notes bound) and this slice must stay rebase-friendly
-- behind it; it applies last positionally after 037 once that PR lands.
--
-- One owned app-data asset store (BR-3): `artwork` records each distinct
-- picked image once, keyed by content hash, with its sniffed media type,
-- pixel dimensions, byte size and alpha presence. The image bytes live in
-- the app-data `assets/` directory under the content hash; the original
-- picked file is never referenced after the copy. `release.cover_artwork_id`
-- is the only ownership link: removing a cover clears that one release's
-- reference and never deletes the shared artwork row or its bytes, so an
-- image shared by several releases stays intact for the others (owner
-- answer Q6, 2026-12-27). The FC-1..FC-9 streaming profile stays advisory
-- (warnings on read), never a gate here; hard safety bounds (byte size,
-- pixel count) are enforced by the writer, mirrored by these CHECKs.
-- Hash hex shape is validated by the writer before any path is built from
-- it; the GLOB check keeps the shape true at the SQL layer too.

CREATE TABLE artwork (
    id TEXT PRIMARY KEY CHECK (length(id) BETWEEN 1 AND 128),
    content_hash TEXT NOT NULL UNIQUE
        CHECK (length(content_hash) = 64 AND content_hash NOT GLOB '*[^0-9a-f]*'),
    media_type TEXT NOT NULL CHECK (media_type IN ('jpeg', 'png', 'webp')),
    width_px INTEGER NOT NULL CHECK (width_px BETWEEN 1 AND 16384),
    height_px INTEGER NOT NULL CHECK (height_px BETWEEN 1 AND 16384),
    byte_size INTEGER NOT NULL CHECK (byte_size BETWEEN 1 AND 67108864),
    has_alpha INTEGER NOT NULL CHECK (has_alpha IN (0, 1)),
    created_at_ms INTEGER NOT NULL CHECK (created_at_ms >= 0)
) STRICT;

ALTER TABLE "release"
    ADD COLUMN cover_artwork_id TEXT REFERENCES artwork(id) ON DELETE SET NULL;

CREATE INDEX release_cover_artwork
    ON "release" (cover_artwork_id);
