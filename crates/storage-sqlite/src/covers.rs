//! Owned release covers (migration 038, releases follow-up step 7).
//!
//! A picked image is copied into the one owned app-data asset store under
//! its SHA-256 content hash; the original file is never referenced after
//! the copy, so deleting or moving it cannot affect the cover. The
//! `artwork` row is shared by content hash: several releases may reference
//! the same row, and removing a cover clears only that release's reference
//! (owner answers Q5/Q6, 2026-12-27). Only the owned image travels in a
//! backup, alongside a hashed manifest verified on restore; thumbnails are
//! a bounded local cache keyed by the same hash and regenerated on demand.
//!
//! Format safety follows SECURITY.md's artwork rules: content sniffing
//! admits only JPEG/PNG/WebP, decoding is bounded by byte-size, dimension,
//! and pixel-count limits, and anything else is rejected before any write.
//! The FC-1..FC-9 streaming profile is advisory only — findings surface as
//! warning codes on read and never block a safely decodable image.

use crate::files::{check_path, private_directory, private_file};
use crate::{Database, Result, StorageError};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

/// Hard bound on one picked cover file, in bytes. Checked before and
/// during the native read; the migration CHECK mirrors it.
pub const MAX_COVER_BYTES: usize = 64 * 1024 * 1024;
/// Hard bound on decoded pixels per cover (decompression safety).
pub const MAX_COVER_PIXELS: u64 = 48_000_000;
/// Hard bound on either pixel dimension of a cover.
pub const MAX_COVER_DIMENSION: u32 = 16_384;
/// Bounded local thumbnail cache: at most this many entries.
pub const MAX_THUMBNAIL_CACHE_ENTRIES: usize = 256;
/// Bounded local thumbnail cache: at most this many total bytes.
pub const MAX_THUMBNAIL_CACHE_BYTES: u64 = 64 * 1024 * 1024;
/// Longest thumbnail edge in pixels (display sizes stay far below this).
const THUMBNAIL_MAX_EDGE: u32 = 320;
/// A cached thumbnail larger than this is treated as corrupt and rebuilt.
const MAX_THUMBNAIL_BYTES: u64 = 2 * 1024 * 1024;
/// FC-1 advisory recommendation: 3000 x 3000.
const RECOMMENDED_COVER_EDGE_PX: u32 = 3000;
/// FC-6 advisory recommendation: smaller than 10,000,000 bytes.
const RECOMMENDED_COVER_MAX_BYTES: u64 = 10_000_000;
/// Backup manifest bounds, so a tampered manifest cannot force unbounded
/// work or allocation during restore.
const MAX_MANIFEST_ASSETS: usize = 100_000;
const MAX_MANIFEST_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ID_BYTES: usize = 128;
const IO_BUFFER_BYTES: usize = 64 * 1024;

/// One release's owned-cover projection. `available` is false when the
/// owned copy is missing or truncated (placeholder + warning semantics);
/// `warnings` carries advisory FC-profile codes and is empty for a fully
/// conforming image. Neither blocks reading the release.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseCover {
    pub artwork_id: String,
    pub media_type: String,
    pub width_px: i64,
    pub height_px: i64,
    pub byte_size: i64,
    pub has_alpha: bool,
    pub available: bool,
    pub warnings: Vec<String>,
}

/// Advisory FC-profile findings for stored dimensions/format. Pure and
/// mechanical: FC-9 content review and FC-8 upscaling stay human concerns.
fn advisory_warnings(
    media_type: &str,
    width_px: u32,
    height_px: u32,
    byte_size: u64,
    has_alpha: bool,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if width_px != height_px {
        warnings.push("cover_not_square".to_owned());
    }
    if width_px.min(height_px) < RECOMMENDED_COVER_EDGE_PX {
        warnings.push("cover_below_recommended_size".to_owned());
    }
    if media_type != "jpeg" {
        warnings.push("cover_format_not_jpeg".to_owned());
    }
    if has_alpha {
        warnings.push("cover_has_alpha".to_owned());
    }
    if byte_size >= RECOMMENDED_COVER_MAX_BYTES {
        warnings.push("cover_above_recommended_byte_size".to_owned());
    }
    warnings
}

#[derive(Clone, Debug)]
struct ArtworkRow {
    id: String,
    content_hash: String,
    media_type: String,
    width_px: i64,
    height_px: i64,
    byte_size: i64,
    has_alpha: bool,
}

fn validate_id(value: &str) -> Result<()> {
    if value.is_empty() || value.len() > MAX_ID_BYTES || value.chars().any(char::is_control) {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn check_timestamp(now_ms: i64) -> Result<()> {
    if now_ms < 0 {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn require_release(connection: &rusqlite::Connection, release_id: &str) -> Result<()> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM \"release\" WHERE id = ?1)",
        [release_id],
        |row| row.get(0),
    )?;
    if exists {
        Ok(())
    } else {
        Err(StorageError::NotFound)
    }
}

fn valid_content_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    hex
}

fn extension_for(media_type: &str) -> Option<&'static str> {
    match media_type {
        "jpeg" => Some("jpg"),
        "png" => Some("png"),
        "webp" => Some("webp"),
        _ => None,
    }
}

fn assets_dir(storage_dir: &Path) -> PathBuf {
    storage_dir.join("assets")
}

fn thumbnail_cache_dir(storage_dir: &Path) -> PathBuf {
    storage_dir.join("asset-cache")
}

/// Content-addressed location of one owned image. The hash is validated
/// before it becomes a path component, so a tampered row can never turn
/// into a path traversal.
fn asset_path(storage_dir: &Path, content_hash: &str, media_type: &str) -> Result<PathBuf> {
    asset_file_in(&assets_dir(storage_dir), content_hash, media_type)
}

/// One owned image file directly inside `directory` (the live asset store
/// or a backup's asset directory, which does not nest a second level).
fn asset_file_in(directory: &Path, content_hash: &str, media_type: &str) -> Result<PathBuf> {
    if !valid_content_hash(content_hash) {
        return Err(StorageError::InvalidCoverImage);
    }
    let extension = extension_for(media_type).ok_or(StorageError::InvalidCoverImage)?;
    Ok(directory.join(format!("{content_hash}.{extension}")))
}

fn thumbnail_path(storage_dir: &Path, content_hash: &str) -> Result<PathBuf> {
    if !valid_content_hash(content_hash) {
        return Err(StorageError::InvalidCoverImage);
    }
    Ok(thumbnail_cache_dir(storage_dir).join(format!("{content_hash}.png")))
}

/// Availability without following links: the owned copy must be a regular
/// file (never a symlink/reparse) of exactly the recorded size.
fn asset_available(storage_dir: &Path, row: &ArtworkRow) -> bool {
    let Ok(path) = asset_path(storage_dir, &row.content_hash, &row.media_type) else {
        return false;
    };
    let Ok(metadata) = std::fs::symlink_metadata(&path) else {
        return false;
    };
    metadata.is_file()
        && !metadata.file_type().is_symlink()
        && row.byte_size >= 0
        && metadata.len() == row.byte_size as u64
}

/// Content sniffing for the SECURITY.md artwork allowlist. The container
/// is decided by magic bytes alone; extensions and decoder guessing play
/// no part in admission.
fn sniff_media_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpeg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("png")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

fn image_format(media_type: &str) -> Option<image::ImageFormat> {
    match media_type {
        "jpeg" => Some(image::ImageFormat::Jpeg),
        "png" => Some(image::ImageFormat::Png),
        "webp" => Some(image::ImageFormat::WebP),
        _ => None,
    }
}

fn decoder_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_COVER_DIMENSION);
    limits.max_image_height = Some(MAX_COVER_DIMENSION);
    // Decoded RGBA/RGB buffers for the pixel cap, plus decoder slack.
    limits.max_alloc = Some(MAX_COVER_PIXELS * 4 + 32 * 1024 * 1024);
    limits
}

/// Decoder limit breaches are the size bound speaking; everything else
/// (corrupt, truncated, exotic codec paths) is an unsupported image.
fn map_decode_error(error: image::ImageError) -> StorageError {
    match error {
        image::ImageError::Limits(_) => StorageError::CoverImageTooLarge,
        _ => StorageError::InvalidCoverImage,
    }
}

/// Reads PNG dimensions from the IHDR chunk (signature 8 bytes, chunk
/// length 4, "IHDR", then width/height as big-endian u32). Anything short
/// or malformed is an invalid image, never a panic.
fn png_dimensions(bytes: &[u8]) -> Result<(u32, u32)> {
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return Err(StorageError::InvalidCoverImage);
    }
    let width_px = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height_px = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    Ok((width_px, height_px))
}

struct DecodedCover {
    media_type: &'static str,
    width_px: u32,
    height_px: u32,
    has_alpha: bool,
    image: image::DynamicImage,
}

/// Bounds-checks the header first (no full decode allocation), then fully
/// decodes under limits so truncated or corrupt bytes are rejected before
/// anything is written. Oversize dimensions/pixels are `CoverImageTooLarge`;
/// every other failure is `InvalidCoverImage`.
fn decode_cover_image(bytes: &[u8]) -> Result<DecodedCover> {
    if bytes.is_empty() {
        return Err(StorageError::InvalidCoverImage);
    }
    if bytes.len() > MAX_COVER_BYTES {
        return Err(StorageError::CoverImageTooLarge);
    }
    let media_type = sniff_media_type(bytes).ok_or(StorageError::InvalidCoverImage)?;
    let format = image_format(media_type).ok_or(StorageError::InvalidCoverImage)?;

    // Dimension bounds are decided from the header alone, before any
    // decode allocation. PNG dimensions are read straight from IHDR (the
    // decoder's header probe insists on image data); JPEG/WebP use the
    // decoder's bounded dimension probe.
    let (width_px, height_px) = if media_type == "png" {
        png_dimensions(bytes)?
    } else {
        let mut header_reader = image::ImageReader::with_format(Cursor::new(bytes), format);
        header_reader.limits(decoder_limits());
        header_reader.into_dimensions().map_err(map_decode_error)?
    };
    if width_px == 0 || height_px == 0 {
        return Err(StorageError::InvalidCoverImage);
    }
    if width_px > MAX_COVER_DIMENSION || height_px > MAX_COVER_DIMENSION {
        return Err(StorageError::CoverImageTooLarge);
    }
    if u64::from(width_px) * u64::from(height_px) > MAX_COVER_PIXELS {
        return Err(StorageError::CoverImageTooLarge);
    }

    let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
    reader.limits(decoder_limits());
    let image = reader.decode().map_err(map_decode_error)?;
    if image.width() != width_px || image.height() != height_px {
        return Err(StorageError::InvalidCoverImage);
    }
    let has_alpha = image.color().has_alpha();
    Ok(DecodedCover {
        media_type,
        width_px,
        height_px,
        has_alpha,
        image,
    })
}

/// Writes `bytes` beside `destination` under a fresh private temp name and
/// renames it into place, so a reader never observes a partial owned copy.
/// The destination directory must already exist.
fn write_file_atomically(destination: &Path, bytes: &[u8]) -> Result<()> {
    let directory = destination.parent().ok_or(StorageError::UnsafeLocation)?;
    let temp = directory.join(format!(".incoming-{}", uuid::Uuid::now_v7()));
    let written = (|| -> Result<()> {
        let mut file = private_file(&temp, true)?;
        file.write_all(bytes)?;
        file.flush()?;
        Ok(())
    })();
    if let Err(error) = written {
        let _ = std::fs::remove_file(&temp);
        return Err(error);
    }
    replace_file(&temp, destination)
}

/// Moves `temp` onto `destination`, replacing any existing file (plain
/// rename cannot overwrite on Windows). Single-owner storage makes the
/// brief remove-then-rename window safe enough for owned copies.
fn replace_file(temp: &Path, destination: &Path) -> Result<()> {
    if std::fs::symlink_metadata(destination).is_ok() {
        std::fs::remove_file(destination)?;
    }
    std::fs::rename(temp, destination)?;
    Ok(())
}

/// Reads at most `limit + 1` bytes so an oversized file is detected by
/// length instead of being loaded whole.
fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>> {
    check_path(path)?;
    let mut file = std::fs::File::open(path)?;
    let mut bytes = Vec::new();
    Read::by_ref(&mut file)
        .take(limit.saturating_add(1))
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Streams a bounded copy while hashing: at most `max_bytes + 1` bytes
/// are ever read or written, and exceeding `max_bytes` aborts with
/// `InvalidCoverImage` (the caller removes the temp file). A planted
/// oversized source therefore cannot fill the disk before the caller's
/// size/digest comparison discards it. The source is hashed as written,
/// and the caller compares size + digest before publishing the temp file.
fn copy_hashing(source: &Path, temp: &Path, max_bytes: u64) -> Result<(u64, String)> {
    check_path(source)?;
    let mut input = std::fs::File::open(source)?;
    let mut output = private_file(temp, true)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; IO_BUFFER_BYTES];
    let mut total: u64 = 0;
    loop {
        let budget = max_bytes.saturating_add(1).saturating_sub(total);
        if budget == 0 {
            return Err(StorageError::InvalidCoverImage);
        }
        let want = usize::try_from(budget.min(IO_BUFFER_BYTES as u64))
            .map_err(|_| StorageError::InvalidCoverImage)?;
        let read = input.read(&mut buffer[..want])?;
        if read == 0 {
            break;
        }
        let chunk = &buffer[..read];
        hasher.update(chunk);
        output.write_all(chunk)?;
        total = total.saturating_add(read as u64);
        if total > max_bytes {
            return Err(StorageError::InvalidCoverImage);
        }
    }
    output.flush()?;
    let digest: Vec<u8> = hasher.finalize().to_vec();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok((total, hex))
}

/// Hashes an existing file with a bounded read (stops one byte past the
/// expected size, so a planted oversized file cannot force a full read).
fn hash_file_bounded(path: &Path, expected_bytes: u64) -> Result<String> {
    check_path(path)?;
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut remaining = expected_bytes.saturating_add(1);
    let mut buffer = vec![0_u8; IO_BUFFER_BYTES];
    loop {
        let want = usize::try_from(remaining.min(IO_BUFFER_BYTES as u64))
            .map_err(|_| StorageError::InvalidCoverImage)?;
        if want == 0 {
            break;
        }
        let read = file.read(&mut buffer[..want])?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        remaining -= read as u64;
    }
    let digest: Vec<u8> = hasher.finalize().to_vec();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok(hex)
}

fn artwork_by_id(
    connection: &rusqlite::Connection,
    artwork_id: &str,
) -> Result<Option<ArtworkRow>> {
    let row = connection
        .query_row(
            "SELECT id, content_hash, media_type, width_px, height_px, byte_size, has_alpha
             FROM artwork WHERE id = ?1",
            [artwork_id],
            |row| {
                Ok(ArtworkRow {
                    id: row.get(0)?,
                    content_hash: row.get(1)?,
                    media_type: row.get(2)?,
                    width_px: row.get(3)?,
                    height_px: row.get(4)?,
                    byte_size: row.get(5)?,
                    has_alpha: row.get::<_, i64>(6)? != 0,
                })
            },
        )
        .optional()?;
    Ok(row)
}

fn artwork_for_release(
    connection: &rusqlite::Connection,
    release_id: &str,
) -> Result<Option<ArtworkRow>> {
    // Pre-038 schemas (subset migration fixtures) have no cover column:
    // a release cannot have an owned cover there, so report none instead
    // of failing the read on the missing column.
    let cover_column: i64 = connection.query_row(
        "SELECT count(*) FROM pragma_table_info('release') WHERE name = 'cover_artwork_id'",
        [],
        |row| row.get(0),
    )?;
    if cover_column == 0 {
        return Ok(None);
    }
    let artwork_id: Option<String> = connection
        .query_row(
            "SELECT cover_artwork_id FROM \"release\" WHERE id = ?1",
            [release_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    match artwork_id {
        Some(id) => artwork_by_id(connection, &id),
        None => Ok(None),
    }
}

fn projection(row: &ArtworkRow, storage_dir: &Path) -> ReleaseCover {
    let width_px = u32::try_from(row.width_px).unwrap_or(0);
    let height_px = u32::try_from(row.height_px).unwrap_or(0);
    let byte_size = u64::try_from(row.byte_size).unwrap_or(0);
    ReleaseCover {
        artwork_id: row.id.clone(),
        media_type: row.media_type.clone(),
        width_px: row.width_px,
        height_px: row.height_px,
        byte_size: row.byte_size,
        has_alpha: row.has_alpha,
        available: asset_available(storage_dir, row),
        warnings: advisory_warnings(
            &row.media_type,
            width_px,
            height_px,
            byte_size,
            row.has_alpha,
        ),
    }
}

/// The cover projection used by release reads. A missing release and a
/// release without a cover both yield `None` here; callers that must
/// distinguish them check release existence first (read_release does).
pub(crate) fn cover_projection(
    connection: &rusqlite::Connection,
    storage_dir: &Path,
    release_id: &str,
) -> Result<Option<ReleaseCover>> {
    Ok(artwork_for_release(connection, release_id)?.map(|row| projection(&row, storage_dir)))
}

/// Outcome of a thumbnail request. `MissingAsset` means the release has a
/// cover but its owned copy is missing or unreadable; the caller renders
/// the placeholder instead of an image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverThumbnail {
    NoCover,
    MissingAsset,
    Png(Vec<u8>),
}

fn thumbnail_dimensions(width_px: u32, height_px: u32) -> (u32, u32) {
    if width_px <= THUMBNAIL_MAX_EDGE && height_px <= THUMBNAIL_MAX_EDGE {
        return (width_px, height_px);
    }
    if width_px >= height_px {
        let scaled_height =
            (u64::from(height_px) * u64::from(THUMBNAIL_MAX_EDGE) / u64::from(width_px)) as u32;
        (THUMBNAIL_MAX_EDGE, scaled_height.max(1))
    } else {
        let scaled_width =
            (u64::from(width_px) * u64::from(THUMBNAIL_MAX_EDGE) / u64::from(height_px)) as u32;
        (scaled_width.max(1), THUMBNAIL_MAX_EDGE)
    }
}

impl Database {
    /// Copies a picked image into the owned asset store and points the
    /// release at it. Validation and decoding complete before any write,
    /// and the reference swap is one transaction, so a rejected or failed
    /// replacement always retains the previous cover. Identical bytes
    /// already owned (by this or another release) are reused, never
    /// duplicated.
    pub fn set_release_cover_from_bytes(
        &mut self,
        release_id: &str,
        bytes: &[u8],
        now_ms: i64,
    ) -> Result<crate::releases::Release> {
        validate_id(release_id)?;
        check_timestamp(now_ms)?;
        let decoded = decode_cover_image(bytes)?;
        let content_hash = sha256_hex(bytes);
        let storage_dir = self.location.directory.clone();
        let destination = asset_path(&storage_dir, &content_hash, decoded.media_type)?;

        if !owned_copy_matches(&destination, &content_hash, bytes.len()) {
            private_directory(&assets_dir(&storage_dir))?;
            write_file_atomically(&destination, bytes)?;
        }

        let artwork_id = uuid::Uuid::now_v7().to_string();
        let byte_size = i64::try_from(bytes.len()).map_err(|_| StorageError::InvalidCoverImage)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            transaction.execute(
                "INSERT INTO artwork
                    (id, content_hash, media_type, width_px, height_px, byte_size, has_alpha, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(content_hash) DO NOTHING",
                rusqlite::params![
                    artwork_id,
                    content_hash,
                    decoded.media_type,
                    i64::from(decoded.width_px),
                    i64::from(decoded.height_px),
                    byte_size,
                    i64::from(decoded.has_alpha),
                    now_ms,
                ],
            )?;
            let stored: ArtworkRow = transaction
                .query_row(
                    "SELECT id, content_hash, media_type, width_px, height_px, byte_size, has_alpha
                     FROM artwork WHERE content_hash = ?1",
                    [&content_hash],
                    |row| {
                        Ok(ArtworkRow {
                            id: row.get(0)?,
                            content_hash: row.get(1)?,
                            media_type: row.get(2)?,
                            width_px: row.get(3)?,
                            height_px: row.get(4)?,
                            byte_size: row.get(5)?,
                            has_alpha: row.get::<_, i64>(6)? != 0,
                        })
                    },
                )
                .optional()?
                .ok_or(StorageError::InvalidSchema)?;
            if stored.media_type != decoded.media_type
                || stored.width_px != i64::from(decoded.width_px)
                || stored.height_px != i64::from(decoded.height_px)
                || stored.byte_size != byte_size
                || stored.has_alpha != decoded.has_alpha
            {
                return Err(StorageError::InvalidSchema);
            }
            transaction.execute(
                "UPDATE \"release\" SET cover_artwork_id = ?1, updated_at_ms = ?2
                 WHERE id = ?3 AND cover_artwork_id IS NOT ?1",
                rusqlite::params![stored.id, now_ms, release_id],
            )?;
            Ok(())
        })?;
        self.read_release(release_id)
    }

    /// Removes only this release's cover reference. The shared artwork row
    /// and its owned bytes stay untouched, so the original pick and every
    /// other release using the same image are unaffected (owner Q6).
    /// Removing when no cover is set is a no-op success.
    pub fn remove_release_cover(
        &mut self,
        release_id: &str,
        now_ms: i64,
    ) -> Result<crate::releases::Release> {
        validate_id(release_id)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            transaction.execute(
                "UPDATE \"release\" SET cover_artwork_id = NULL, updated_at_ms = ?1
                 WHERE id = ?2 AND cover_artwork_id IS NOT NULL",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })?;
        self.read_release(release_id)
    }

    /// Returns the bounded local thumbnail for a release cover, generating
    /// and caching it by content hash on first use. The cache is bounded
    /// by entry count and total bytes with oldest-first eviction; a
    /// missing or corrupt owned copy yields `MissingAsset`, never an error.
    pub fn release_cover_thumbnail(&self, release_id: &str) -> Result<CoverThumbnail> {
        validate_id(release_id)?;
        require_release(&self.connection, release_id)?;
        let Some(row) = artwork_for_release(&self.connection, release_id)? else {
            return Ok(CoverThumbnail::NoCover);
        };
        if !asset_available(&self.location.directory, &row) {
            return Ok(CoverThumbnail::MissingAsset);
        }
        let cache_path = thumbnail_path(&self.location.directory, &row.content_hash)?;
        if let Ok(bytes) = read_bounded(&cache_path, MAX_THUMBNAIL_BYTES)
            && !bytes.is_empty()
            && bytes.len() as u64 <= MAX_THUMBNAIL_BYTES
        {
            touch_file(&cache_path);
            return Ok(CoverThumbnail::Png(bytes));
        }

        let Ok(source_path) =
            asset_path(&self.location.directory, &row.content_hash, &row.media_type)
        else {
            return Ok(CoverThumbnail::MissingAsset);
        };
        let Ok(bytes) = read_bounded(&source_path, MAX_COVER_BYTES as u64) else {
            return Ok(CoverThumbnail::MissingAsset);
        };
        if bytes.len() as i64 != row.byte_size {
            return Ok(CoverThumbnail::MissingAsset);
        }
        let Ok(decoded) = decode_cover_image(&bytes) else {
            return Ok(CoverThumbnail::MissingAsset);
        };
        if decoded.media_type != row.media_type
            || i64::from(decoded.width_px) != row.width_px
            || i64::from(decoded.height_px) != row.height_px
        {
            return Ok(CoverThumbnail::MissingAsset);
        }
        let (target_width, target_height) =
            thumbnail_dimensions(decoded.width_px, decoded.height_px);
        let thumbnail = if (target_width, target_height) == (decoded.width_px, decoded.height_px) {
            decoded.image
        } else {
            decoded.image.resize(
                target_width,
                target_height,
                image::imageops::FilterType::Triangle,
            )
        };
        let mut png = Vec::new();
        if thumbnail
            .write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png)
            .is_err()
        {
            return Ok(CoverThumbnail::MissingAsset);
        }
        // The cache is disposable: a write failure still returns the
        // freshly generated thumbnail and simply regenerates next time.
        if private_directory(&thumbnail_cache_dir(&self.location.directory)).is_ok()
            && write_file_atomically(&cache_path, &png).is_ok()
        {
            evict_thumbnail_cache(&self.location.directory);
        }
        Ok(CoverThumbnail::Png(png))
    }
}

/// True when the content-addressed file already holds exactly these bytes
/// (same size and same digest), so no copy is needed.
fn owned_copy_matches(destination: &Path, content_hash: &str, byte_count: usize) -> bool {
    let Ok(metadata) = std::fs::symlink_metadata(destination) else {
        return false;
    };
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || metadata.len() != byte_count as u64
    {
        return false;
    }
    hash_file_bounded(destination, byte_count as u64).is_ok_and(|hash| hash == content_hash)
}

fn touch_file(path: &Path) {
    if let Ok(file) = std::fs::OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(std::time::SystemTime::now());
    }
}

/// Evicts oldest thumbnails until the cache is within both bounds.
/// Best-effort: cache housekeeping never fails a thumbnail request.
fn evict_thumbnail_cache(storage_dir: &Path) {
    let directory = thumbnail_cache_dir(storage_dir);
    let Ok(entries) = std::fs::read_dir(&directory) else {
        return;
    };
    let mut cached: Vec<(PathBuf, u64, std::time::SystemTime)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(hash) = name.strip_suffix(".png") else {
            continue;
        };
        if !valid_content_hash(hash) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        let modified = metadata
            .modified()
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        cached.push((path, metadata.len(), modified));
    }
    cached.sort_by_key(|(_, _, modified)| *modified);
    let mut total_bytes: u64 = cached.iter().map(|(_, size, _)| *size).sum();
    let mut count = cached.len();
    for (path, size, _) in &cached {
        if count <= MAX_THUMBNAIL_CACHE_ENTRIES && total_bytes <= MAX_THUMBNAIL_CACHE_BYTES {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            count -= 1;
            total_bytes -= *size;
        }
    }
}

/// What a backup-with-assets run produced. Paths stay native-only; only
/// counts cross to any caller decision-making.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetBackupInfo {
    pub database_backup_path: PathBuf,
    pub assets_backup_dir: PathBuf,
    pub copied_assets: usize,
    pub missing_assets: usize,
}

/// Restore outcome for owned images. Missing or corrupt assets are
/// reported by content hash and never fail the restore: the database
/// restore that precedes this step stands, and affected covers read back
/// as unavailable (placeholder + warning).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetRestoreReport {
    pub manifest_found: bool,
    pub manifest_invalid: bool,
    pub restored_assets: usize,
    pub already_present_assets: usize,
    pub missing_asset_hashes: Vec<String>,
    pub corrupt_asset_hashes: Vec<String>,
}

impl AssetRestoreReport {
    fn empty(found: bool, invalid: bool) -> Self {
        Self {
            manifest_found: found,
            manifest_invalid: invalid,
            restored_assets: 0,
            already_present_assets: 0,
            missing_asset_hashes: Vec::new(),
            corrupt_asset_hashes: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AssetManifest {
    version: u32,
    assets: Vec<AssetManifestEntry>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AssetManifestEntry {
    content_hash: String,
    media_type: String,
    byte_size: u64,
    width_px: u32,
    height_px: u32,
}

fn manifest_entry_valid(entry: &AssetManifestEntry) -> bool {
    valid_content_hash(&entry.content_hash)
        && extension_for(&entry.media_type).is_some()
        && entry.byte_size >= 1
        && entry.byte_size <= MAX_COVER_BYTES as u64
        && entry.width_px >= 1
        && entry.height_px >= 1
        && entry.width_px <= MAX_COVER_DIMENSION
        && entry.height_px <= MAX_COVER_DIMENSION
        && u64::from(entry.width_px) * u64::from(entry.height_px) <= MAX_COVER_PIXELS
}

/// Sibling directory holding one database backup's owned images and its
/// manifest: `<uuid>.backup.db` travels with `<uuid>.assets/`.
fn assets_backup_dir(database_backup: &Path) -> Option<PathBuf> {
    let name = database_backup.file_name()?.to_str()?;
    let stem = name.strip_suffix(".backup.db")?;
    let parent = database_backup.parent()?;
    Some(parent.join(format!("{stem}.assets")))
}

impl Database {
    /// Creates the usual verified database backup plus the owned images
    /// it references (BR-3/Q5: backup carries the owned image only, never
    /// cache thumbnails or originals). Each copied file is hash-verified
    /// while copying; a missing or corrupt owned copy is counted and left
    /// out of the asset directory, with its manifest entry still recorded
    /// so restore can report it precisely. The manifest is written last.
    pub fn create_backup_with_assets(&mut self) -> Result<AssetBackupInfo> {
        let asset_count: i64 =
            self.connection
                .query_row("SELECT count(*) FROM artwork", [], |row| row.get(0))?;
        if asset_count < 0 || asset_count as usize > MAX_MANIFEST_ASSETS {
            return Err(StorageError::Conflict);
        }
        let database_backup_path = self.create_backup()?;
        let Some(assets_dir) = assets_backup_dir(&database_backup_path) else {
            return Err(StorageError::InvalidBackup);
        };
        private_directory(&assets_dir)?;

        let mut statement = self.connection.prepare(
            "SELECT content_hash, media_type, byte_size, width_px, height_px
             FROM artwork ORDER BY content_hash",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(statement);

        let storage_dir = self.location.directory.clone();
        let mut copied_assets = 0_usize;
        let mut missing_assets = 0_usize;
        let mut manifest_assets = Vec::with_capacity(rows.len());
        for (content_hash, media_type, byte_size, width_px, height_px) in &rows {
            let entry = AssetManifestEntry {
                content_hash: (*content_hash).clone(),
                media_type: (*media_type).clone(),
                byte_size: u64::try_from(*byte_size).unwrap_or(0),
                width_px: u32::try_from(*width_px).unwrap_or(0),
                height_px: u32::try_from(*height_px).unwrap_or(0),
            };
            manifest_assets.push(entry.clone());
            let (Ok(source), Ok(destination)) = (
                asset_path(&storage_dir, content_hash, media_type),
                asset_file_in(&assets_dir, content_hash, media_type),
            ) else {
                missing_assets += 1;
                continue;
            };
            if !owned_copy_matches(&source, content_hash, entry.byte_size as usize) {
                missing_assets += 1;
                continue;
            }
            let temp = assets_dir.join(format!(".incoming-{}", uuid::Uuid::now_v7()));
            match copy_hashing(&source, &temp, entry.byte_size) {
                Ok((copied_bytes, digest))
                    if copied_bytes == entry.byte_size && digest == *content_hash =>
                {
                    match replace_file(&temp, &destination) {
                        Ok(()) => copied_assets += 1,
                        Err(error) => {
                            let _ = std::fs::remove_file(&temp);
                            return Err(error);
                        }
                    }
                }
                Ok(_) => {
                    let _ = std::fs::remove_file(&temp);
                    missing_assets += 1;
                }
                Err(error) => {
                    let _ = std::fs::remove_file(&temp);
                    return Err(error);
                }
            }
        }

        let manifest = AssetManifest {
            version: 1,
            assets: manifest_assets,
        };
        let manifest_bytes = serde_json::to_vec(&manifest).map_err(|_| StorageError::Io)?;
        if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(StorageError::Conflict);
        }
        write_file_atomically(&assets_dir.join("manifest.json"), &manifest_bytes)?;
        Ok(AssetBackupInfo {
            database_backup_path,
            assets_backup_dir: assets_dir,
            copied_assets,
            missing_assets,
        })
    }

    /// Restores owned images from the asset directory traveling with a
    /// database backup (after `Database::recover_to` into a fresh
    /// location). Every manifest entry is verified by streaming hash
    /// before its file is published into the asset store; missing or
    /// corrupt entries are reported by hash and never fail the restore.
    /// A missing or malformed manifest likewise reports instead of
    /// erroring, so image trouble can never block a database restore.
    pub fn restore_assets_from_backup(
        &mut self,
        database_backup: &Path,
    ) -> Result<AssetRestoreReport> {
        let Some(backup_assets_dir) = assets_backup_dir(database_backup) else {
            return Ok(AssetRestoreReport::empty(false, false));
        };
        let manifest_path = backup_assets_dir.join("manifest.json");
        if std::fs::symlink_metadata(&manifest_path).is_err() {
            return Ok(AssetRestoreReport::empty(false, false));
        }
        let Ok(manifest_bytes) = read_bounded(&manifest_path, MAX_MANIFEST_BYTES) else {
            return Ok(AssetRestoreReport::empty(true, true));
        };
        if manifest_bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Ok(AssetRestoreReport::empty(true, true));
        }
        let Ok(manifest) = serde_json::from_slice::<AssetManifest>(&manifest_bytes) else {
            return Ok(AssetRestoreReport::empty(true, true));
        };
        if manifest.version != 1 || manifest.assets.len() > MAX_MANIFEST_ASSETS {
            return Ok(AssetRestoreReport::empty(true, true));
        }

        let storage_dir = self.location.directory.clone();
        private_directory(&assets_dir(&storage_dir))?;
        let mut report = AssetRestoreReport {
            manifest_found: true,
            manifest_invalid: false,
            restored_assets: 0,
            already_present_assets: 0,
            missing_asset_hashes: Vec::new(),
            corrupt_asset_hashes: Vec::new(),
        };
        for entry in &manifest.assets {
            if !manifest_entry_valid(entry) {
                if valid_content_hash(&entry.content_hash) {
                    report.corrupt_asset_hashes.push(entry.content_hash.clone());
                }
                continue;
            }
            let expected_size = entry.byte_size as usize;
            let (Ok(source), Ok(destination)) = (
                asset_file_in(&backup_assets_dir, &entry.content_hash, &entry.media_type),
                asset_path(&storage_dir, &entry.content_hash, &entry.media_type),
            ) else {
                report.corrupt_asset_hashes.push(entry.content_hash.clone());
                continue;
            };
            if owned_copy_matches(&destination, &entry.content_hash, expected_size) {
                report.already_present_assets += 1;
                continue;
            }
            let present = std::fs::symlink_metadata(&source)
                .is_ok_and(|metadata| metadata.is_file() && !metadata.file_type().is_symlink());
            if !present {
                report.missing_asset_hashes.push(entry.content_hash.clone());
                continue;
            }
            let temp = assets_dir(&storage_dir).join(format!(".incoming-{}", uuid::Uuid::now_v7()));
            match copy_hashing(&source, &temp, entry.byte_size) {
                Ok((copied_bytes, digest))
                    if copied_bytes == entry.byte_size && digest == entry.content_hash =>
                {
                    match replace_file(&temp, &destination) {
                        Ok(()) => report.restored_assets += 1,
                        Err(_) => {
                            let _ = std::fs::remove_file(&temp);
                            report.corrupt_asset_hashes.push(entry.content_hash.clone());
                        }
                    }
                }
                Ok(_) => {
                    let _ = std::fs::remove_file(&temp);
                    report.corrupt_asset_hashes.push(entry.content_hash.clone());
                }
                Err(_) => {
                    let _ = std::fs::remove_file(&temp);
                    report.corrupt_asset_hashes.push(entry.content_hash.clone());
                }
            }
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::releases::ReleaseKind;
    use std::path::PathBuf;

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-storage-covers-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("cover test directory");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn storage(&self) -> PathBuf {
            self.path().join("storage")
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn png_bytes(width: u32, height: u32, rgba: bool) -> Vec<u8> {
        let image = if rgba {
            image::DynamicImage::ImageRgba8(image::ImageBuffer::from_pixel(
                width,
                height,
                image::Rgba([10, 20, 30, 128]),
            ))
        } else {
            image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
                width,
                height,
                image::Rgb([10, 20, 30]),
            ))
        };
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .expect("encode png fixture");
        bytes
    }

    fn jpeg_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
            width,
            height,
            image::Rgb([200, 30, 40]),
        ));
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Jpeg)
            .expect("encode jpeg fixture");
        bytes
    }

    fn webp_bytes(width: u32, height: u32) -> Vec<u8> {
        use image::ImageEncoder;
        let image = image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
            width,
            height,
            image::Rgb([1, 2, 3]),
        ));
        let mut bytes = Vec::new();
        let mut cursor = Cursor::new(&mut bytes);
        let encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut cursor);
        encoder
            .write_image(
                image.as_bytes(),
                width,
                height,
                image::ExtendedColorType::Rgb8,
            )
            .expect("encode webp fixture");
        bytes
    }

    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc: u32 = 0xffff_ffff;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                let mask = (crc & 1).wrapping_neg();
                crc = (crc >> 1) ^ (0xedb8_8320 & mask);
            }
        }
        !crc
    }

    fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
        let mut chunk = Vec::new();
        chunk.extend_from_slice(&(data.len() as u32).to_be_bytes());
        chunk.extend_from_slice(kind);
        chunk.extend_from_slice(data);
        let mut crc_data = Vec::with_capacity(4 + data.len());
        crc_data.extend_from_slice(kind);
        crc_data.extend_from_slice(data);
        chunk.extend_from_slice(&crc32(&crc_data).to_be_bytes());
        chunk
    }

    /// Signature + IHDR + IEND only: enough for header dimension checks,
    /// which must reject before any full decode is attempted.
    fn png_header_only(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&width.to_be_bytes());
        ihdr.extend_from_slice(&height.to_be_bytes());
        ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
        bytes.extend_from_slice(&png_chunk(b"IHDR", &ihdr));
        bytes.extend_from_slice(&png_chunk(b"IEND", &[]));
        bytes
    }

    fn create_release(database: &mut Database, title: &str, now_ms: i64) -> String {
        database
            .create_release(title, ReleaseKind::Album, now_ms)
            .expect("create release")
            .id
    }

    fn thumbnail_png(database: &Database, release_id: &str) -> Vec<u8> {
        match database
            .release_cover_thumbnail(release_id)
            .expect("thumbnail request")
        {
            CoverThumbnail::Png(bytes) => bytes,
            other => panic!("expected png thumbnail, got {other:?}"),
        }
    }

    #[test]
    fn set_cover_copies_bytes_and_survives_source_deletion_and_restart() {
        let directory = TestDirectory::new();
        let picked = directory.path().join("picked-original.png");
        std::fs::write(&picked, png_bytes(64, 48, false)).expect("write picked fixture");
        let source_bytes = std::fs::read(&picked).expect("read picked fixture");

        let release_id = {
            let mut database = Database::open(directory.path()).unwrap();
            let release_id = create_release(&mut database, "Copy album", 100);
            let release = database
                .set_release_cover_from_bytes(&release_id, &source_bytes, 110)
                .unwrap();
            let cover = release.cover.expect("cover present after set");
            assert_eq!(cover.media_type, "png");
            assert_eq!(cover.width_px, 64);
            assert_eq!(cover.height_px, 48);
            assert!(!cover.has_alpha);
            assert!(cover.available);
            assert_eq!(
                cover.warnings,
                vec![
                    "cover_not_square",
                    "cover_below_recommended_size",
                    "cover_format_not_jpeg"
                ]
            );
            let thumbnail = thumbnail_png(&database, &release_id);
            assert!(thumbnail.starts_with(&[0x89, b'P', b'N', b'G']));
            release_id
        };

        // Deleting the original pick cannot affect the owned copy.
        std::fs::remove_file(&picked).unwrap();
        let database = Database::open(directory.path()).unwrap();
        let release = database.read_release(&release_id).unwrap();
        let cover = release.cover.expect("cover survives restart");
        assert!(cover.available);
        assert!(thumbnail_png(&database, &release_id).len() > 8);

        // The thumbnail cache is disposable: deleting it regenerates.
        std::fs::remove_dir_all(directory.storage().join("asset-cache")).unwrap();
        assert!(thumbnail_png(&database, &release_id).len() > 8);
        assert!(
            directory
                .storage()
                .join("asset-cache")
                .join(format!("{}.png", sha256_hex(&source_bytes)))
                .is_file()
        );
    }

    #[test]
    fn webp_cover_is_accepted_and_thumbnailed() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let release_id = create_release(&mut database, "WebP album", 100);
        let release = database
            .set_release_cover_from_bytes(&release_id, &webp_bytes(24, 24), 110)
            .unwrap();
        let cover = release.cover.expect("webp cover present");
        assert_eq!(cover.media_type, "webp");
        assert!(cover.available);
        assert!(thumbnail_png(&database, &release_id).len() > 8);
    }

    #[test]
    fn failed_replacement_retains_previous_cover_for_every_unsafe_class() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let release_id = create_release(&mut database, "Safe album", 100);
        let valid = png_bytes(8, 8, false);
        let kept = database
            .set_release_cover_from_bytes(&release_id, &valid, 110)
            .unwrap()
            .cover
            .expect("initial cover");
        let kept_thumbnail = thumbnail_png(&database, &release_id);

        let truncated = valid[..valid.len() / 2].to_vec();
        let rejected: Vec<(Vec<u8>, StorageError)> = vec![
            (Vec::new(), StorageError::InvalidCoverImage),
            (b"not an image".to_vec(), StorageError::InvalidCoverImage),
            (
                b"<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>".to_vec(),
                StorageError::InvalidCoverImage,
            ),
            (
                b"GIF89a\x01\x00\x01\x00\x00\x00\x00".to_vec(),
                StorageError::InvalidCoverImage,
            ),
            (truncated, StorageError::InvalidCoverImage),
            (png_header_only(20_000, 1), StorageError::CoverImageTooLarge),
            (
                png_header_only(8_000, 8_000),
                StorageError::CoverImageTooLarge,
            ),
            (
                vec![0_u8; MAX_COVER_BYTES + 1],
                StorageError::CoverImageTooLarge,
            ),
        ];
        for (index, (bytes, expected_error)) in rejected.into_iter().enumerate() {
            assert_eq!(
                database.set_release_cover_from_bytes(&release_id, &bytes, 120),
                Err(expected_error),
                "rejected case {index}"
            );
            let release = database.read_release(&release_id).unwrap();
            let cover = release.cover.expect("previous cover retained");
            assert_eq!(cover.artwork_id, kept.artwork_id, "rejected case {index}");
            assert_eq!(
                thumbnail_png(&database, &release_id),
                kept_thumbnail,
                "rejected case {index}"
            );
        }
    }

    #[test]
    fn shared_image_removal_clears_only_the_selected_release() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let first = create_release(&mut database, "First", 100);
        let second = create_release(&mut database, "Second", 101);
        let shared = jpeg_bytes(16, 16);

        let first_cover = database
            .set_release_cover_from_bytes(&first, &shared, 110)
            .unwrap()
            .cover
            .expect("first cover");
        let second_cover = database
            .set_release_cover_from_bytes(&second, &shared, 111)
            .unwrap()
            .cover
            .expect("second cover");
        assert_eq!(first_cover.artwork_id, second_cover.artwork_id);
        let asset_files = std::fs::read_dir(directory.storage().join("assets"))
            .unwrap()
            .count();
        assert_eq!(asset_files, 1, "identical bytes are stored once");

        let first_after = database.remove_release_cover(&first, 120).unwrap();
        assert!(first_after.cover.is_none());
        let second_after = database.read_release(&second).unwrap();
        let second_cover = second_after.cover.expect("other album unaffected");
        assert_eq!(second_cover.artwork_id, first_cover.artwork_id);
        assert!(second_cover.available);
        assert!(!thumbnail_png(&database, &second).is_empty());
        assert!(
            directory
                .storage()
                .join("assets")
                .join(format!("{}.jpg", sha256_hex(&shared)))
                .is_file()
        );

        // Removing again is a no-op success, and thumbnail reports no cover.
        assert!(
            database
                .remove_release_cover(&first, 121)
                .unwrap()
                .cover
                .is_none()
        );
        assert_eq!(
            database.release_cover_thumbnail(&first).unwrap(),
            CoverThumbnail::NoCover
        );
    }

    #[test]
    fn advisory_warnings_follow_the_fc_profile_without_blocking() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();

        let conforming = create_release(&mut database, "Conforming", 100);
        let cover = database
            .set_release_cover_from_bytes(&conforming, &jpeg_bytes(3000, 3000), 110)
            .unwrap()
            .cover
            .expect("3000x3000 jpeg accepted");
        assert!(cover.warnings.is_empty(), "got {:?}", cover.warnings);
        assert!(cover.available);

        let small_alpha = create_release(&mut database, "Small alpha", 101);
        let cover = database
            .set_release_cover_from_bytes(&small_alpha, &png_bytes(100, 100, true), 111)
            .unwrap()
            .cover
            .expect("small alpha png accepted");
        assert!(cover.has_alpha);
        assert_eq!(
            cover.warnings,
            vec![
                "cover_below_recommended_size",
                "cover_format_not_jpeg",
                "cover_has_alpha"
            ]
        );

        let wide = create_release(&mut database, "Wide", 102);
        let cover = database
            .set_release_cover_from_bytes(&wide, &jpeg_bytes(4000, 3000), 112)
            .unwrap()
            .cover
            .expect("wide jpeg accepted");
        assert_eq!(cover.warnings, vec!["cover_not_square"]);
    }

    #[test]
    fn cover_operations_reject_unknown_release_and_invalid_arguments() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let bytes = png_bytes(4, 4, false);
        assert_eq!(
            database.set_release_cover_from_bytes("missing-release", &bytes, 100),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.remove_release_cover("missing-release", 100),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.release_cover_thumbnail("missing-release"),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.set_release_cover_from_bytes("", &bytes, 100),
            Err(StorageError::Conflict)
        );
        let existing = create_release(&mut database, "Real", 100);
        assert_eq!(
            database.set_release_cover_from_bytes(&existing, &bytes, -1),
            Err(StorageError::Conflict)
        );
        assert!(database.read_release(&existing).unwrap().cover.is_none());
    }

    #[test]
    fn thumbnail_cache_stays_bounded_over_many_covers() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let mut last_release = String::new();
        for index in 0..(MAX_THUMBNAIL_CACHE_ENTRIES + 4) {
            let release_id = create_release(&mut database, &format!("Thumb {index}"), 100);
            let image = image::DynamicImage::ImageRgb8(image::ImageBuffer::from_pixel(
                1,
                1,
                image::Rgb([index as u8, (index >> 8) as u8, 7]),
            ));
            let mut bytes = Vec::new();
            image
                .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
                .expect("encode tiny png");
            database
                .set_release_cover_from_bytes(&release_id, &bytes, 110)
                .unwrap();
            assert!(!thumbnail_png(&database, &release_id).is_empty());
            last_release = release_id;
        }
        let cached = std::fs::read_dir(directory.storage().join("asset-cache"))
            .unwrap()
            .count();
        assert!(cached <= MAX_THUMBNAIL_CACHE_ENTRIES, "cached {cached}");
        // Eviction never loses the image itself: regeneration still works.
        assert!(!thumbnail_png(&database, &last_release).is_empty());
    }

    #[test]
    fn backup_carries_owned_images_and_restore_verifies_into_a_fresh_location() {
        let directory = TestDirectory::new();
        let shared_jpeg = jpeg_bytes(16, 16);
        let png = png_bytes(8, 8, false);
        let (first, second, third) = {
            let mut database = Database::open(directory.path()).unwrap();
            let first = create_release(&mut database, "First", 100);
            let second = create_release(&mut database, "Second", 101);
            let third = create_release(&mut database, "Third", 102);
            database
                .set_release_cover_from_bytes(&first, &shared_jpeg, 110)
                .unwrap();
            database
                .set_release_cover_from_bytes(&second, &shared_jpeg, 111)
                .unwrap();
            database
                .set_release_cover_from_bytes(&third, &png, 112)
                .unwrap();
            // A cached thumbnail exists locally but must not travel.
            assert!(!thumbnail_png(&database, &first).is_empty());
            let info = database.create_backup_with_assets().unwrap();
            assert_eq!(info.copied_assets, 2, "shared image stored once");
            assert_eq!(info.missing_assets, 0);
            let backed_up_files = std::fs::read_dir(&info.assets_backup_dir).unwrap().count();
            assert_eq!(backed_up_files, 3, "two owned images plus manifest");
            assert!(info.assets_backup_dir.join("manifest.json").is_file());
            (first, second, third)
        };

        let recovered_directory = TestDirectory::new();
        let backup_path = std::fs::read_dir(directory.storage().join("backups"))
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .find(|path| path.to_string_lossy().ends_with(".backup.db"))
            .expect("database backup file");
        let mut recovered = Database::recover_to(&backup_path, recovered_directory.path()).unwrap();
        for release_id in [&first, &second, &third] {
            let cover = recovered
                .read_release(release_id)
                .unwrap()
                .cover
                .expect("cover reference restored");
            assert!(!cover.available, "no image files in fresh location yet");
        }

        let report = recovered.restore_assets_from_backup(&backup_path).unwrap();
        assert!(report.manifest_found);
        assert!(!report.manifest_invalid);
        assert_eq!(report.restored_assets, 2);
        assert!(report.missing_asset_hashes.is_empty());
        assert!(report.corrupt_asset_hashes.is_empty());
        for release_id in [&first, &second, &third] {
            assert!(
                recovered
                    .read_release(release_id)
                    .unwrap()
                    .cover
                    .expect("cover restored")
                    .available
            );
        }
        assert!(!thumbnail_png(&recovered, &first).is_empty());

        let second_report = recovered.restore_assets_from_backup(&backup_path).unwrap();
        assert_eq!(second_report.already_present_assets, 2);
        assert_eq!(second_report.restored_assets, 0);
    }

    #[test]
    fn restore_reports_missing_and_corrupt_assets_without_blocking() {
        let directory = TestDirectory::new();
        let jpeg = jpeg_bytes(16, 16);
        let png = png_bytes(8, 8, false);
        let backup_path = {
            let mut database = Database::open(directory.path()).unwrap();
            let first = create_release(&mut database, "First", 100);
            let second = create_release(&mut database, "Second", 101);
            database
                .set_release_cover_from_bytes(&first, &jpeg, 110)
                .unwrap();
            database
                .set_release_cover_from_bytes(&second, &png, 111)
                .unwrap();
            let info = database.create_backup_with_assets().unwrap();
            assert_eq!(info.copied_assets, 2);
            // Lose one owned image from the backup; corrupt the other.
            std::fs::remove_file(
                info.assets_backup_dir
                    .join(format!("{}.png", sha256_hex(&png))),
            )
            .unwrap();
            let corrupt_path = info
                .assets_backup_dir
                .join(format!("{}.jpg", sha256_hex(&jpeg)));
            let mut corrupted = std::fs::read(&corrupt_path).unwrap();
            let middle = corrupted.len() / 2;
            corrupted[middle] ^= 0xff;
            std::fs::write(&corrupt_path, &corrupted).unwrap();
            info.database_backup_path
        };

        let recovered_directory = TestDirectory::new();
        let mut recovered = Database::recover_to(&backup_path, recovered_directory.path()).unwrap();
        let report = recovered.restore_assets_from_backup(&backup_path).unwrap();
        assert!(report.manifest_found);
        assert!(!report.manifest_invalid);
        assert_eq!(report.restored_assets, 0);
        assert_eq!(report.missing_asset_hashes, vec![sha256_hex(&png)]);
        assert_eq!(report.corrupt_asset_hashes, vec![sha256_hex(&jpeg)]);

        // Database restore stands; both covers degrade to unavailable.
        let releases = recovered.list_releases(10, None).unwrap();
        assert_eq!(releases.releases.len(), 2);
        for release in &releases.releases {
            let cover = release.cover.as_ref().expect("cover reference kept");
            assert!(!cover.available);
            assert_eq!(
                recovered.release_cover_thumbnail(&release.id).unwrap(),
                CoverThumbnail::MissingAsset
            );
        }
    }

    #[test]
    fn restore_without_or_with_malformed_manifest_reports_instead_of_erroring() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let release_id = create_release(&mut database, "Plain", 100);
        database
            .set_release_cover_from_bytes(&release_id, &png_bytes(8, 8, false), 110)
            .unwrap();

        // A plain database backup carries no asset directory at all.
        let plain_backup = database.create_backup().unwrap();
        let plain_directory = TestDirectory::new();
        let mut plain_recovered =
            Database::recover_to(&plain_backup, plain_directory.path()).unwrap();
        let report = plain_recovered
            .restore_assets_from_backup(&plain_backup)
            .unwrap();
        assert!(!report.manifest_found);
        assert!(!report.manifest_invalid);
        assert_eq!(report.restored_assets, 0);

        // A malformed manifest is reported, never an error.
        let info = database.create_backup_with_assets().unwrap();
        std::fs::write(info.assets_backup_dir.join("manifest.json"), b"not json").unwrap();
        let recovered_directory = TestDirectory::new();
        let mut recovered =
            Database::recover_to(&info.database_backup_path, recovered_directory.path()).unwrap();
        let report = recovered
            .restore_assets_from_backup(&info.database_backup_path)
            .unwrap();
        assert!(report.manifest_found);
        assert!(report.manifest_invalid);
        assert_eq!(report.restored_assets, 0);
    }

    #[test]
    fn migration_038_upgrades_existing_releases_without_a_cover() {
        use crate::migrations::MIGRATIONS;
        let directory = TestDirectory::new();
        let release_id = {
            let database = Database::open_with_migrations(
                directory.path(),
                &MIGRATIONS[..MIGRATIONS.len() - 1],
            )
            .unwrap();
            assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len() - 1);
            // Raw insert: cover-aware reads only exist at the full schema.
            database
                .connection
                .execute(
                    "INSERT INTO \"release\"
                        (id, title, kind, notes, archived_at_ms, requires_audio,
                         created_at_ms, updated_at_ms)
                     VALUES ('before-covers', 'Before covers', 'album', '', NULL, 0, 100, 100)",
                    [],
                )
                .unwrap();
            "before-covers".to_owned()
        };

        let mut upgraded = Database::open(directory.path()).unwrap();
        assert_eq!(upgraded.schema_version().unwrap(), MIGRATIONS.len());
        let release = upgraded.read_release(&release_id).unwrap();
        assert!(release.cover.is_none());
        let release = upgraded
            .set_release_cover_from_bytes(&release_id, &png_bytes(4, 4, false), 110)
            .unwrap();
        assert!(release.cover.expect("cover after upgrade").available);
    }

    #[test]
    fn copy_hashing_aborts_past_the_byte_limit_without_copying_the_rest() {
        let directory = TestDirectory::new();
        let content = vec![7_u8; 1024 * 1024];
        let source = directory.path().join("planted.bin");
        std::fs::write(&source, &content).unwrap();

        // Past the limit: aborts during the copy, having written at most
        // limit + 1 bytes to the temp file — never the whole source.
        let temp = directory.path().join("copy-temp.bin");
        assert_eq!(
            copy_hashing(&source, &temp, 1024),
            Err(StorageError::InvalidCoverImage)
        );
        let written = std::fs::metadata(&temp).unwrap().len();
        assert!(
            written <= 1025,
            "temp holds {written} bytes, expected <= 1025"
        );

        // Exactly at the limit still succeeds with the matching digest.
        let exact_temp = directory.path().join("copy-exact.bin");
        let (copied, digest) = copy_hashing(&source, &exact_temp, content.len() as u64).unwrap();
        assert_eq!(copied, content.len() as u64);
        assert_eq!(digest, sha256_hex(&content));
    }

    #[test]
    fn restore_aborts_an_oversized_planted_asset_without_publishing_it() {
        let directory = TestDirectory::new();
        let jpeg = jpeg_bytes(16, 16);
        let backup_path = {
            let mut database = Database::open(directory.path()).unwrap();
            let release_id = create_release(&mut database, "Planted", 100);
            database
                .set_release_cover_from_bytes(&release_id, &jpeg, 110)
                .unwrap();
            let info = database.create_backup_with_assets().unwrap();
            assert_eq!(info.copied_assets, 1);
            // Grow the backed-up image far past its manifest size.
            let planted = info
                .assets_backup_dir
                .join(format!("{}.jpg", sha256_hex(&jpeg)));
            let mut file = std::fs::OpenOptions::new()
                .append(true)
                .open(&planted)
                .unwrap();
            file.write_all(&vec![0_u8; 4 * 1024 * 1024]).unwrap();
            info.database_backup_path
        };

        let recovered_directory = TestDirectory::new();
        let mut recovered = Database::recover_to(&backup_path, recovered_directory.path()).unwrap();
        let report = recovered.restore_assets_from_backup(&backup_path).unwrap();
        assert!(report.manifest_found);
        assert_eq!(report.restored_assets, 0);
        assert!(report.missing_asset_hashes.is_empty());
        assert_eq!(report.corrupt_asset_hashes, vec![sha256_hex(&jpeg)]);

        // Nothing was published and no temp copy was left behind.
        let restored_assets = recovered_directory.storage().join("assets");
        let leftovers: Vec<_> = std::fs::read_dir(&restored_assets)
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .collect();
        assert!(leftovers.is_empty(), "leftovers: {leftovers:?}");
        let releases = recovered.list_releases(10, None).unwrap();
        let cover = releases.releases[0].cover.as_ref().expect("cover kept");
        assert!(!cover.available);
    }
}
