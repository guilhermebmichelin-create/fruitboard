//! Phase 7 safe local media protocol (issue #506).
//!
//! Explicit native media-read authority (A1), opaque short-lived playback
//! sessions, a dedicated `fruitboard-media` URI-scheme protocol handler,
//! bounded header probing, single-range streaming, and read-sharing
//! non-destructive file authority (T-12). Renderer inputs are strict,
//! versioned, and contain opaque IDs/fingerprints only — never paths. The
//! sole approved token transport is the `mediaSrc` URL query returned by
//! session creation (A6); tokens, paths, filenames, range headers, and raw
//! OS errors never enter logs (fixed diagnostic codes only), and
//! token/path-bearing types derive no `Debug` or `Serialize`.

use super::{
    AppError, COMMAND_SCHEMA_VERSION, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode,
};
use crate::storage_failed;
use crate::{decode_request, invalid_request};
use fruitboard_storage::{
    Database, ExportAssociationPlaybackGate, ExportFormat, ExportPlaybackSubject, StorageError,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const MAX_REQUEST_BYTES: usize = 4096;
const MAX_OPAQUE_ID_BYTES: usize = 128;
/// A5 enforceable bound: absolute playback-session lifetime.
#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
const SESSION_TTL_MS: u64 = 10 * 60 * 1000;
/// A5 enforceable bound: fixed-prefix header probe (never allocates from
/// declared container lengths).
#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
const PROBE_BYTES: usize = 64 * 1024;
/// A5 enforceable bound: largest supported export (aligned with the #503
/// enumeration candidate ceiling). Streaming stays range-bounded, so this
/// is not a whole-file memory bound.
const MAX_MEDIA_FILE_BYTES: u64 = 4 * 1024 * 1024 * 1024;
/// A5 enforceable bound: bytes per protocol response. Tauri protocol
/// bodies are in-memory vectors, so this cap is the hard native memory
/// bound together with the concurrency cap below.
const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
/// A5 enforceable bound: concurrent protocol requests for the one session.
const MAX_CONCURRENT_REQUESTS: usize = 4;

pub(crate) const MEDIA_SCHEME: &str = "fruitboard-media";
pub(crate) const MEDIA_HOST: &str = "fruitboard-media.localhost";
const MEDIA_PATH: &str = "/play";
const WINDOW_LABEL: &str = "main";
/// A2 origin contract: the packaged app origin and the development origin.
/// Anything else presenting an `Origin` is refused before file access.
const ALLOWED_APP_ORIGINS: [&str; 2] = ["http://tauri.localhost", "http://127.0.0.1:1420"];
const ERROR_BODY: &[u8] = b"Media unavailable.\n";
const RANGE_ERROR_BODY: &[u8] = b"Requested range not satisfiable.\n";

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct CreateSessionRequest {
    schema_version: u64,
    association_id: String,
    expected_fingerprint: String,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct StopSessionRequest {
    schema_version: u64,
    session_id: String,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct ScanRootGrantRequest {
    schema_version: u64,
    scan_root_id: String,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateSessionResponse {
    pub(crate) session_id: String,
    /// Sole approved token transport (A6): the token appears only in this
    /// URL's query component, never in its path.
    pub(crate) media_src: String,
    pub(crate) expires_at_ms: u64,
    pub(crate) format: &'static str,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StopSessionResponse {
    pub(crate) session_id: String,
    pub(crate) revoked: bool,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MediaGrantResponse {
    pub(crate) scan_root_id: String,
    pub(crate) media_read_granted: bool,
    pub(crate) media_read_granted_at_ms: Option<i64>,
}

/// One live playback capability. Holds the token in native memory only;
/// deliberately no `Debug`/`Serialize`.
struct PlaybackSession {
    token: String,
    #[allow(dead_code)]
    session_id: String,
    association_id: String,
    fingerprint: String,
    scan_root_id: String,
    #[allow(dead_code)]
    window_label: &'static str,
    expires_at_ms: u64,
    /// Revocation generation captured at mint; a mismatch means the
    /// session was replaced or revoked while a request was in flight.
    generation: u64,
}

#[derive(Default)]
struct SessionMap {
    current: Option<PlaybackSession>,
    generation: u64,
}

pub(crate) struct Service {
    database: Arc<Mutex<Database>>,
    sessions: Mutex<SessionMap>,
    in_flight: AtomicUsize,
}

impl Service {
    pub(crate) fn new(database: Arc<Mutex<Database>>) -> Self {
        Self {
            database,
            sessions: Mutex::new(SessionMap::default()),
            in_flight: AtomicUsize::new(0),
        }
    }

    /// Revoke every live session (app shutdown / renderer failure).
    pub(crate) fn revoke_all_sessions(&self) {
        if let Ok(mut sessions) = self.sessions.lock() {
            sessions.current = None;
            sessions.generation = sessions.generation.saturating_add(1);
        }
    }

    fn revoke_current(&self) {
        self.revoke_all_sessions();
    }

    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    fn revoke_for_root(&self, scan_root_id: &str) {
        if let Ok(mut sessions) = self.sessions.lock()
            && sessions
                .current
                .as_ref()
                .is_some_and(|session| session.scan_root_id == scan_root_id)
        {
            sessions.current = None;
            sessions.generation = sessions.generation.saturating_add(1);
        }
    }

    fn load_subject(&self, association_id: &str) -> Result<ExportPlaybackSubject, AppError> {
        let database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .load_export_playback_subject(association_id)
            .map_err(|error| match error {
                StorageError::NotFound => AppError::new(
                    ErrorCode::NotFound,
                    DiagnosticCode::ExportAssociationNotFound,
                ),
                StorageError::Busy => {
                    AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
                }
                StorageError::Conflict => AppError::new(
                    ErrorCode::Conflict,
                    DiagnosticCode::ExportAssociationConflict,
                ),
                _ => storage_failed(),
            })
    }

    pub(crate) fn grant_media_read(
        &self,
        request: ScanRootGrantRequest,
        now_ms: u64,
    ) -> Result<MediaGrantResponse, AppError> {
        #[cfg(not(feature = "media-playback"))]
        {
            let _ = (&request, now_ms);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::MediaPlaybackDisabled,
            ))
        }
        #[cfg(feature = "media-playback")]
        {
            let now_i64 = i64::try_from(now_ms)
                .ok()
                .filter(|value| *value > 0)
                .ok_or_else(invalid_request)?;
            let granted_at_ms = {
                let mut database = self.database.lock().map_err(|_| storage_failed())?;
                database
                    .grant_scan_root_media_read(&request.scan_root_id, now_i64)
                    .map_err(|error| match error {
                        StorageError::NotFound => {
                            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
                        }
                        StorageError::Conflict => AppError::new(
                            ErrorCode::Conflict,
                            DiagnosticCode::ExportAssociationConflict,
                        ),
                        StorageError::Busy => {
                            AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
                        }
                        _ => storage_failed(),
                    })?
            };
            Ok(MediaGrantResponse {
                scan_root_id: request.scan_root_id,
                media_read_granted: true,
                media_read_granted_at_ms: Some(granted_at_ms),
            })
        }
    }

    pub(crate) fn revoke_media_read(
        &self,
        request: ScanRootGrantRequest,
    ) -> Result<MediaGrantResponse, AppError> {
        // Revocation is intentionally not feature-gated: a grant recorded by
        // a playback-enabled build must stay withdrawable in every build,
        // or it could never be taken back where playback is disabled.
        {
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            database
                .revoke_scan_root_media_read(&request.scan_root_id)
                .map_err(|error| match error {
                    StorageError::NotFound => {
                        AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
                    }
                    StorageError::Conflict => AppError::new(
                        ErrorCode::Conflict,
                        DiagnosticCode::ExportAssociationConflict,
                    ),
                    StorageError::Busy => {
                        AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
                    }
                    _ => storage_failed(),
                })?;
        }
        self.revoke_for_root(&request.scan_root_id);
        Ok(MediaGrantResponse {
            scan_root_id: request.scan_root_id,
            media_read_granted: false,
            media_read_granted_at_ms: None,
        })
    }

    pub(crate) fn create_session(
        &self,
        request: CreateSessionRequest,
        now_ms: u64,
    ) -> Result<CreateSessionResponse, AppError> {
        #[cfg(not(feature = "media-playback"))]
        {
            let _ = (&request, now_ms);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::MediaPlaybackDisabled,
            ))
        }
        #[cfg(feature = "media-playback")]
        {
            self.create_session_enabled(request, now_ms)
        }
    }

    #[cfg(feature = "media-playback")]
    fn create_session_enabled(
        &self,
        request: CreateSessionRequest,
        now_ms: u64,
    ) -> Result<CreateSessionResponse, AppError> {
        let subject = self.load_subject(&request.association_id)?;
        if subject.fingerprint != request.expected_fingerprint {
            return Err(AppError::new(
                ErrorCode::Conflict,
                DiagnosticCode::MediaSourceChanged,
            ));
        }
        if subject.playback_gate != ExportAssociationPlaybackGate::ConfirmedCurrent {
            return Err(AppError::new(
                ErrorCode::AccessDenied,
                DiagnosticCode::MediaNotConfirmed,
            ));
        }
        if !has_usable_media_read_grant(subject.media_read_granted_at_ms) {
            return Err(AppError::new(
                ErrorCode::AccessDenied,
                DiagnosticCode::MediaReadGrantRequired,
            ));
        }
        if subject.byte_size == 0 || subject.byte_size > MAX_MEDIA_FILE_BYTES {
            return Err(AppError::new(
                ErrorCode::ResourceLimit,
                DiagnosticCode::MediaFileTooLarge,
            ));
        }
        let expected = ExpectedMediaSource::from_subject(&subject).ok_or_else(|| {
            AppError::new(
                ErrorCode::AccessDenied,
                DiagnosticCode::MediaAuthorityRefused,
            )
        })?;
        // Bounded header probe at explicit activation only (OQ-4): the
        // stored format and the sniffed container must agree before any
        // session exists.
        let prefix = read_media_range(&expected.root, &expected.locator, &expected, 0, PROBE_BYTES)
            .map_err(map_authority_error)?;
        let format = sniff_media_format(&prefix, subject.format).map_err(|()| {
            AppError::new(
                ErrorCode::Unsupported,
                DiagnosticCode::MediaFormatUnsupported,
            )
        })?;

        let token = new_token();
        let session_id = uuid::Uuid::now_v7().simple().to_string();
        let expires_at_ms = now_ms.saturating_add(SESSION_TTL_MS);
        {
            let mut sessions = self.sessions.lock().map_err(|_| storage_failed())?;
            sessions.generation = sessions.generation.saturating_add(1);
            let generation = sessions.generation;
            // One active stream globally (A5): minting replaces any prior.
            sessions.current = Some(PlaybackSession {
                token: token.clone(),
                session_id: session_id.clone(),
                association_id: request.association_id.clone(),
                fingerprint: request.expected_fingerprint.clone(),
                scan_root_id: expected.scan_root_id.clone(),
                window_label: WINDOW_LABEL,
                expires_at_ms,
                generation,
            });
        }
        Ok(CreateSessionResponse {
            session_id,
            media_src: format!("http://{MEDIA_HOST}{MEDIA_PATH}?token={token}"),
            expires_at_ms,
            format: format.as_str(),
        })
    }

    pub(crate) fn stop_session(
        &self,
        request: StopSessionRequest,
    ) -> Result<StopSessionResponse, AppError> {
        #[cfg(not(feature = "media-playback"))]
        {
            let _ = &request;
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::MediaPlaybackDisabled,
            ))
        }
        #[cfg(feature = "media-playback")]
        {
            let revoked = {
                let mut sessions = self.sessions.lock().map_err(|_| storage_failed())?;
                let matches = sessions
                    .current
                    .as_ref()
                    .is_some_and(|session| session.session_id == request.session_id);
                if matches {
                    sessions.current = None;
                    sessions.generation = sessions.generation.saturating_add(1);
                }
                matches
            };
            Ok(StopSessionResponse {
                session_id: request.session_id,
                revoked,
            })
        }
    }

    /// Serve one protocol request. Pure with respect to Tauri types so the
    /// full rejection/range/session matrix is unit-testable; the handler
    /// closure in `lib.rs` only adapts `http::Request`/`Response`.
    pub(crate) fn serve(
        &self,
        request: &MediaProtocolRequest,
        now_ms: u64,
    ) -> MediaProtocolResponse {
        let token = match parse_media_route(request) {
            Ok(token) => token,
            Err(rejection) => return rejection.response(),
        };

        // Snapshot the live session and verify the capability + lifetime.
        let snapshot = {
            let sessions = match self.sessions.lock() {
                Ok(guard) => guard,
                Err(_) => return fixed_error(404),
            };
            let Some(session) = sessions.current.as_ref() else {
                return fixed_error(404);
            };
            if !constant_time_eq(session.token.as_bytes(), token.as_bytes()) {
                return fixed_error(404);
            }
            if now_ms >= session.expires_at_ms {
                drop(sessions);
                self.revoke_current();
                return fixed_error(410);
            }
            (
                session.association_id.clone(),
                session.fingerprint.clone(),
                session.scan_root_id.clone(),
                session.generation,
            )
        };
        let (association_id, fingerprint, scan_root_id, generation) = snapshot;

        // Bounded concurrency gate (A5): no queue, fixed busy refusal.
        let Some(_guard) = InFlightGuard::acquire(&self.in_flight) else {
            return fixed_error(429);
        };

        // Bounded freshness checkpoint (A3): re-resolve the association,
        // gate, grant, and root against current stored rows.
        let subject = match self.load_subject(&association_id) {
            Ok(subject) => subject,
            Err(_) => {
                self.revoke_current();
                return fixed_error(404);
            }
        };
        let live = subject.playback_gate == ExportAssociationPlaybackGate::ConfirmedCurrent
            && subject.fingerprint == fingerprint
            && subject.media_read_granted_at_ms.is_some()
            && subject.scan_root_id.as_deref() == Some(scan_root_id.as_str())
            && subject.byte_size > 0
            && subject.byte_size <= MAX_MEDIA_FILE_BYTES;
        if !live {
            self.revoke_current();
            return fixed_error(404);
        }
        let Some(expected) = ExpectedMediaSource::from_subject(&subject) else {
            self.revoke_current();
            return fixed_error(404);
        };

        let size = subject.byte_size;
        let (status, content_range, read_len) = match request.range.as_deref() {
            None => {
                if size <= MAX_RESPONSE_BYTES as u64 {
                    (200, None, size as usize)
                } else {
                    // Bounded prefix: the native cap is the enforceable
                    // memory bound; the player continues with ranges.
                    (
                        206,
                        Some((0, MAX_RESPONSE_BYTES as u64 - 1)),
                        MAX_RESPONSE_BYTES,
                    )
                }
            }
            Some(header) => match parse_media_range(header, size) {
                Ok((start, end_inclusive)) => {
                    let span = (end_inclusive - start + 1).min(MAX_RESPONSE_BYTES as u64);
                    (206, Some((start, start + span - 1)), span as usize)
                }
                Err(()) => {
                    return MediaProtocolResponse {
                        status: 416,
                        headers: vec![
                            ("Content-Type".into(), "text/plain".into()),
                            ("Content-Range".into(), format!("bytes */{size}")),
                            ("Cache-Control".into(), "no-store".into()),
                            ("X-Content-Type-Options".into(), "nosniff".into()),
                        ],
                        body: RANGE_ERROR_BODY.to_vec(),
                    };
                }
            },
        };
        let range_start = content_range.map(|(start, _)| start).unwrap_or(0);

        let is_head = request.method == "HEAD";
        let body = if is_head {
            if validate_media_source(&expected.root, &expected.locator, &expected).is_err() {
                self.revoke_current();
                return fixed_error(404);
            }
            Vec::new()
        } else {
            match read_media_range(
                &expected.root,
                &expected.locator,
                &expected,
                range_start,
                read_len,
            ) {
                Ok(bytes) => bytes,
                Err(_) => {
                    self.revoke_current();
                    return fixed_error(404);
                }
            }
        };

        // Fence late responses: if the session was replaced/revoked while
        // reading, do not deliver the bytes.
        {
            let sessions = match self.sessions.lock() {
                Ok(guard) => guard,
                Err(_) => return fixed_error(404),
            };
            let still_current = sessions
                .current
                .as_ref()
                .is_some_and(|session| session.generation == generation);
            if !still_current {
                return fixed_error(404);
            }
        }

        let sent_len = if is_head {
            read_len as u64
        } else {
            body.len() as u64
        };
        let actual_range = content_range
            .map(|(start, _)| (start, start.saturating_add(sent_len).saturating_sub(1)));
        let mut headers: Vec<(String, String)> = vec![
            (
                "Content-Type".into(),
                media_content_type(subject.format).into(),
            ),
            ("Content-Length".into(), sent_len.to_string()),
            ("Accept-Ranges".into(), "bytes".into()),
            ("Cache-Control".into(), "no-store".into()),
            ("X-Content-Type-Options".into(), "nosniff".into()),
        ];
        if let Some((start, end)) = actual_range {
            headers.push((
                "Content-Range".into(),
                format!("bytes {start}-{end}/{size}"),
            ));
        }
        headers.extend(cors_headers(request.origin.as_deref()));
        MediaProtocolResponse {
            status,
            headers,
            body,
        }
    }
}

struct InFlightGuard<'a>(&'a AtomicUsize);

impl<'a> InFlightGuard<'a> {
    fn acquire(counter: &'a AtomicUsize) -> Option<Self> {
        let previous = counter.fetch_add(1, Ordering::SeqCst);
        if previous >= MAX_CONCURRENT_REQUESTS {
            counter.fetch_sub(1, Ordering::SeqCst);
            None
        } else {
            Some(Self(counter))
        }
    }
}

impl Drop for InFlightGuard<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Protocol request fields the handler needs. Carries the token, so it
/// derives no `Debug`/`Serialize`.
pub(crate) struct MediaProtocolRequest {
    pub(crate) webview_label: String,
    pub(crate) method: String,
    pub(crate) scheme: String,
    pub(crate) host: Option<String>,
    pub(crate) path: String,
    pub(crate) query: Option<String>,
    pub(crate) range: Option<String>,
    pub(crate) origin: Option<String>,
}

pub(crate) struct MediaProtocolResponse {
    pub(crate) status: u16,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
enum RouteRejection {
    NotFound,
    MethodNotAllowed,
    Forbidden,
}

impl RouteRejection {
    fn response(self) -> MediaProtocolResponse {
        match self {
            Self::NotFound => fixed_error(404),
            Self::MethodNotAllowed => fixed_error(405),
            Self::Forbidden => fixed_error(403),
        }
    }
}

fn fixed_error(status: u16) -> MediaProtocolResponse {
    let mut headers: Vec<(String, String)> = vec![
        ("Content-Type".into(), "text/plain".into()),
        ("Cache-Control".into(), "no-store".into()),
        ("X-Content-Type-Options".into(), "nosniff".into()),
    ];
    if status == 405 {
        headers.push(("Allow".into(), "GET, HEAD".into()));
    }
    MediaProtocolResponse {
        status,
        headers,
        body: ERROR_BODY.to_vec(),
    }
}

/// Exact scheme/host/path/query parsing (never string-prefix matching).
/// The token is accepted only as the single `token` query parameter.
fn parse_media_route(request: &MediaProtocolRequest) -> Result<String, RouteRejection> {
    if request.webview_label != WINDOW_LABEL {
        return Err(RouteRejection::NotFound);
    }
    if request.method != "GET" && request.method != "HEAD" {
        return Err(RouteRejection::MethodNotAllowed);
    }
    let host_ok = (request.scheme == "http" && request.host.as_deref() == Some(MEDIA_HOST))
        || (request.scheme == MEDIA_SCHEME && request.host.as_deref() == Some("localhost"));
    if !host_ok {
        return Err(RouteRejection::NotFound);
    }
    if request.path != MEDIA_PATH {
        return Err(RouteRejection::NotFound);
    }
    if let Some(origin) = request.origin.as_deref()
        && !ALLOWED_APP_ORIGINS.contains(&origin)
    {
        return Err(RouteRejection::Forbidden);
    }
    let query = request.query.as_deref().ok_or(RouteRejection::NotFound)?;
    let mut pairs = query.split('&');
    let (first, second) = (pairs.next(), pairs.next());
    if second.is_some() {
        return Err(RouteRejection::NotFound);
    }
    let pair = first.ok_or(RouteRejection::NotFound)?;
    let mut parts = pair.splitn(2, '=');
    let (key, value) = (
        parts.next().ok_or(RouteRejection::NotFound)?,
        parts.next().ok_or(RouteRejection::NotFound)?,
    );
    if key != "token" || parts.next().is_some() || !valid_token(value) {
        return Err(RouteRejection::NotFound);
    }
    Ok(value.to_owned())
}

fn valid_token(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn cors_headers(origin: Option<&str>) -> Vec<(String, String)> {
    // A2: echo only an allowlisted app origin; never `*`. CORP
    // `same-origin` is deliberately omitted because the media origin
    // differs from the application origin (T-04).
    match origin {
        Some(origin) if ALLOWED_APP_ORIGINS.contains(&origin) => vec![
            ("Access-Control-Allow-Origin".into(), origin.to_owned()),
            ("Vary".into(), "Origin".into()),
        ],
        _ => Vec::new(),
    }
}

fn media_content_type(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Wav => "audio/wav",
        ExportFormat::Mp3 => "audio/mpeg",
        ExportFormat::Flac => "audio/flac",
    }
}

#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
fn new_token() -> String {
    // Two v7 UUIDs: timestamp plus per-UUID randomness from the OS-backed
    // generator, hex-encoded to the fixed 64-character token shape.
    format!(
        "{:032x}{:032x}",
        uuid::Uuid::now_v7().as_u128(),
        uuid::Uuid::now_v7().as_u128()
    )
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right) {
        difference |= a ^ b;
    }
    difference == 0
}

/// Stored identity/fingerprint expectation for the read-sharing authority.
#[allow(dead_code)]
struct ExpectedMediaSource {
    scan_root_id: String,
    root: String,
    locator: String,
    byte_size: u64,
    modified_at_ns: i64,
    identity_volume_serial: String,
    identity_file_id: String,
}

impl ExpectedMediaSource {
    fn from_subject(subject: &ExportPlaybackSubject) -> Option<Self> {
        Some(Self {
            scan_root_id: subject.scan_root_id.clone()?,
            root: subject.root_canonical_path.clone()?,
            locator: subject.locator.clone()?,
            byte_size: subject.byte_size,
            modified_at_ns: subject.modified_at_ns,
            identity_volume_serial: subject.identity_volume_serial.clone(),
            identity_file_id: subject.identity_file_id.clone(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum AuthorityFailure {
    /// Identity/size/mtime changed since enumeration.
    Changed,
    /// Reparse/offline/placement/shape refusal.
    Refused,
}

#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
fn map_authority_error(failure: AuthorityFailure) -> AppError {
    match failure {
        AuthorityFailure::Changed => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::MediaSourceChanged)
        }
        AuthorityFailure::Refused => AppError::new(
            ErrorCode::AccessDenied,
            DiagnosticCode::MediaAuthorityRefused,
        ),
    }
}

/// Bounded container sniffing over a fixed prefix. Never allocates from
/// declared lengths; the stored format must match the container.
#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
fn sniff_media_format(prefix: &[u8], stored: ExportFormat) -> Result<ExportFormat, ()> {
    let detected = match stored {
        ExportFormat::Wav => {
            if sniff_wav(prefix) {
                ExportFormat::Wav
            } else {
                return Err(());
            }
        }
        ExportFormat::Mp3 => {
            if sniff_mp3(prefix) {
                ExportFormat::Mp3
            } else {
                return Err(());
            }
        }
        ExportFormat::Flac => {
            if sniff_flac(prefix) {
                ExportFormat::Flac
            } else {
                return Err(());
            }
        }
    };
    Ok(detected)
}

#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
fn sniff_wav(prefix: &[u8]) -> bool {
    if prefix.len() < 12 || &prefix[0..4] != b"RIFF" || &prefix[8..12] != b"WAVE" {
        return false;
    }
    let mut position = 12usize;
    for _ in 0..64 {
        if position + 8 > prefix.len() {
            return false;
        }
        let chunk_id = &prefix[position..position + 4];
        let chunk_size = u32::from_le_bytes([
            prefix[position + 4],
            prefix[position + 5],
            prefix[position + 6],
            prefix[position + 7],
        ]) as usize;
        if chunk_id == b"fmt " {
            // Oversized or truncated declared fmt chunks refuse (T-02): the
            // whole chunk must fit the fixed prefix, and legitimate PCM and
            // extensible fmt chunks are far below this bound.
            let chunk_end = position
                .checked_add(8)
                .and_then(|value| value.checked_add(chunk_size));
            if !(16..=4096).contains(&chunk_size) || chunk_end.is_none_or(|end| end > prefix.len())
            {
                return false;
            }
            let fmt = &prefix[position + 8..];
            let audio_format = u16::from_le_bytes([fmt[0], fmt[1]]);
            let channels = u16::from_le_bytes([fmt[2], fmt[3]]) as u32;
            let sample_rate = u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]);
            let byte_rate = u32::from_le_bytes([fmt[8], fmt[9], fmt[10], fmt[11]]);
            let block_align = u16::from_le_bytes([fmt[12], fmt[13]]) as u32;
            let bits_per_sample = u16::from_le_bytes([fmt[14], fmt[15]]) as u32;
            // WAV PCM only for v1; float and compressed variants refuse.
            if audio_format != 1
                || !(1..=64).contains(&channels)
                || sample_rate == 0
                || sample_rate > 768_000
                || byte_rate == 0
                || !matches!(bits_per_sample, 8 | 16 | 24 | 32)
            {
                return false;
            }
            return block_align == channels * (bits_per_sample / 8);
        }
        let Some(next) = position
            .checked_add(8)
            .and_then(|value| value.checked_add(chunk_size))
            .map(|value| value + (chunk_size & 1))
        else {
            return false;
        };
        position = next;
    }
    false
}

#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
fn sniff_mp3(prefix: &[u8]) -> bool {
    if prefix.starts_with(b"ID3") {
        // ID3v2 major version 2, 3, or 4. Frame validity beyond the tag is
        // the decoder's domain; the probe stays inside its fixed prefix.
        return prefix.len() >= 10 && (2..=4).contains(&prefix[3]);
    }
    if prefix.len() < 4 {
        return false;
    }
    let [first, second, third, _] = [prefix[0], prefix[1], prefix[2], prefix[3]];
    if first != 0xFF || second & 0xE0 != 0xE0 {
        return false;
    }
    let version_bits = (second >> 3) & 0x3;
    let layer_bits = (second >> 1) & 0x3;
    let bitrate_index = (third >> 4) & 0xF;
    let sample_index = (third >> 2) & 0x3;
    version_bits != 0b01
        && layer_bits != 0b00
        && bitrate_index != 0
        && bitrate_index != 0xF
        && sample_index != 0b11
}

/// RFC 9110 single-range parsing. Returns inclusive `(start, end)`.
fn parse_media_range(header: &str, size: u64) -> Result<(u64, u64), ()> {
    if size == 0 {
        return Err(());
    }
    let lowered = header.trim().to_ascii_lowercase();
    let spec = lowered.strip_prefix("bytes=").ok_or(())?;
    if spec.is_empty()
        || spec.contains(',')
        || spec.bytes().any(|byte| byte == b' ' || byte == b'\t')
    {
        return Err(());
    }
    let (start_text, end_text) = spec.split_once('-').ok_or(())?;
    if end_text.contains('-') {
        return Err(());
    }
    let parse_digits = |text: &str| -> Result<u64, ()> {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(());
        }
        text.parse::<u64>().map_err(|_| ())
    };
    if start_text.is_empty() {
        let suffix = parse_digits(end_text)?;
        if suffix == 0 {
            return Err(());
        }
        let start = size.saturating_sub(suffix);
        return Ok((start, size - 1));
    }
    let start = parse_digits(start_text)?;
    if start >= size {
        return Err(());
    }
    let end = if end_text.is_empty() {
        size - 1
    } else {
        parse_digits(end_text)?.min(size - 1)
    };
    if end < start {
        return Err(());
    }
    Ok((start, end))
}

#[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
fn sniff_flac(prefix: &[u8]) -> bool {
    // "fLaC" + first metadata block must be a complete STREAMINFO
    // (type 0, 34-byte body): 4 + 4 + 34 = 42 bytes.
    prefix.len() >= 42
        && &prefix[0..4] == b"fLaC"
        && prefix[4] & 0x7F == 0
        && u32::from_be_bytes([0, prefix[5], prefix[6], prefix[7]]) == 34
}

/// Validate the source through the read-sharing authority without reading
/// content, so header-only requests are fenced exactly like ranged reads.
fn validate_media_source(
    root: &str,
    locator: &str,
    expected: &ExpectedMediaSource,
) -> Result<(), AuthorityFailure> {
    #[cfg(all(windows, feature = "media-playback"))]
    {
        windows_authority::open_validated(root, locator, expected).map(|_| ())
    }
    #[cfg(not(all(windows, feature = "media-playback")))]
    {
        let _ = (root, locator, expected);
        Err(AuthorityFailure::Refused)
    }
}

/// Read one bounded range through the read-sharing authority. Handles are
/// held only for this synchronous read and dropped immediately (T-12).
fn read_media_range(
    root: &str,
    locator: &str,
    expected: &ExpectedMediaSource,
    start: u64,
    max_len: usize,
) -> Result<Vec<u8>, AuthorityFailure> {
    #[cfg(all(windows, feature = "media-playback"))]
    {
        windows_authority::read_range(root, locator, expected, start, max_len)
    }
    #[cfg(not(all(windows, feature = "media-playback")))]
    {
        let _ = (root, locator, expected, start, max_len);
        Err(AuthorityFailure::Refused)
    }
}

#[cfg(all(windows, feature = "media-playback"))]
mod windows_authority {
    use super::{AuthorityFailure, ExpectedMediaSource};
    use fruitboard_media_enumeration::ExportLocator;
    use std::fs::{File, OpenOptions};
    use std::io::{Read, Seek, SeekFrom};
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};

    const FILE_SHARE_READ: u32 = 0x1;
    const FILE_SHARE_WRITE: u32 = 0x2;
    const FILE_SHARE_DELETE: u32 = 0x4;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    // OFFLINE | RECALL_ON_OPEN | RECALL_ON_DATA_ACCESS: never hydrate.
    const EXCLUDED_ATTRIBUTES: u32 = 0x1000 | 0x40000 | 0x400000;
    const FILE_ID_INFO_CLASS: u32 = 18;
    const FILE_STANDARD_INFO_CLASS: u32 = 1;

    #[repr(C)]
    struct FileIdInfo {
        volume_serial_number: u64,
        file_id: [u8; 16],
    }

    #[repr(C)]
    struct FileStandardInfo {
        allocation_size: i64,
        end_of_file: i64,
        number_of_links: u32,
        delete_pending: u8,
        directory: u8,
        _reserved: [u8; 2],
    }

    #[repr(C)]
    struct FileBasicInfo {
        creation_time: i64,
        last_access_time: i64,
        last_write_time: i64,
        change_time: i64,
        file_attributes: u32,
        _reserved: u32,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(
            file_handle: *mut std::ffi::c_void,
            info_class: u32,
            buffer: *mut std::ffi::c_void,
            buffer_size: u32,
        ) -> i32;
        fn GetVolumeInformationW(
            root_path_name: *const u16,
            volume_name_buffer: *mut u16,
            volume_name_size: u32,
            volume_serial_number: *mut u32,
            maximum_component_length: *mut u32,
            file_system_flags: *mut u32,
            file_system_name_buffer: *mut u16,
            file_system_name_size: u32,
        ) -> i32;
    }

    fn last_modified_ns(file: &File) -> Option<i64> {
        let mut info = FileBasicInfo {
            creation_time: 0,
            last_access_time: 0,
            last_write_time: 0,
            change_time: 0,
            file_attributes: 0,
            _reserved: 0,
        };
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                0, // FileBasicInfo
                (&mut info as *mut FileBasicInfo).cast(),
                size_of::<FileBasicInfo>() as u32,
            )
        };
        if ok == 0 {
            return None;
        }
        let intervals = i128::from(info.last_write_time);
        // FILETIME epoch (1601) to Unix epoch, in 100-ns intervals.
        const EPOCH_OFFSET_100NS: i128 = 116_444_736_000_000_000;
        i64::try_from((intervals - EPOCH_OFFSET_100NS) * 100).ok()
    }

    fn file_identity(file: &File) -> Option<(u64, u128, u32)> {
        let mut id_info = FileIdInfo {
            volume_serial_number: 0,
            file_id: [0; 16],
        };
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FILE_ID_INFO_CLASS,
                (&mut id_info as *mut FileIdInfo).cast(),
                size_of::<FileIdInfo>() as u32,
            )
        };
        if ok == 0 {
            return None;
        }
        let mut standard = FileStandardInfo {
            allocation_size: 0,
            end_of_file: 0,
            number_of_links: 0,
            delete_pending: 0,
            directory: 0,
            _reserved: [0; 2],
        };
        let ok = unsafe {
            GetFileInformationByHandleEx(
                file.as_raw_handle(),
                FILE_STANDARD_INFO_CLASS,
                (&mut standard as *mut FileStandardInfo).cast(),
                size_of::<FileStandardInfo>() as u32,
            )
        };
        if ok == 0 {
            return None;
        }
        Some((
            id_info.volume_serial_number,
            u128::from_le_bytes(id_info.file_id),
            standard.number_of_links,
        ))
    }

    pub(super) fn volume_is_local_ntfs(root: &Path) -> bool {
        // GetVolumeInformationW wants the volume root ("C:\\"), not an
        // arbitrary directory below it.
        let root_text = root.to_string_lossy();
        let bytes = root_text.as_bytes();
        let volume_root: &str = if bytes.len() >= 3 && bytes[1] == b':' {
            &root_text[..3]
        } else {
            root_text.as_ref()
        };
        let mut wide: Vec<u16> = volume_root.encode_utf16().collect();
        wide.push(0);
        let mut fs_name = [0u16; 16];
        let ok = unsafe {
            GetVolumeInformationW(
                wide.as_ptr(),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                fs_name.as_mut_ptr(),
                fs_name.len() as u32,
            )
        };
        if ok == 0 {
            return false;
        }
        let end = fs_name
            .iter()
            .position(|unit| *unit == 0)
            .unwrap_or(fs_name.len());
        String::from_utf16_lossy(&fs_name[..end]) == "NTFS"
    }

    fn attributes_of(path: &Path) -> Result<u32, AuthorityFailure> {
        use std::os::windows::fs::MetadataExt;
        let metadata = std::fs::symlink_metadata(path).map_err(|_| AuthorityFailure::Refused)?;
        Ok(metadata.file_attributes())
    }

    fn open_directory(path: &Path) -> Result<File, AuthorityFailure> {
        let metadata = std::fs::symlink_metadata(path).map_err(|_| AuthorityFailure::Refused)?;
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            return Err(AuthorityFailure::Refused);
        }
        let attributes = attributes_of(path)?;
        if attributes & (FILE_ATTRIBUTE_REPARSE_POINT | EXCLUDED_ATTRIBUTES) != 0 {
            return Err(AuthorityFailure::Refused);
        }
        // Directories pin their names (no delete sharing) while the read
        // runs, but allow ordinary descendant writes.
        OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .map_err(|_| AuthorityFailure::Refused)
    }

    fn open_leaf(path: &Path) -> Result<File, AuthorityFailure> {
        let metadata = std::fs::symlink_metadata(path).map_err(|_| AuthorityFailure::Refused)?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            return Err(AuthorityFailure::Refused);
        }
        let attributes = attributes_of(path)?;
        if attributes & (FILE_ATTRIBUTE_REPARSE_POINT | EXCLUDED_ATTRIBUTES) != 0 {
            return Err(AuthorityFailure::Refused);
        }
        // Read-sharing leaf: concurrent writers/replacers are never blocked
        // for the playback duration (T-12).
        OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .map_err(|_| AuthorityFailure::Refused)
    }

    /// Open and fully validate the leaf. Ancestor handles are returned so
    /// the caller holds them for the synchronous read only.
    pub(super) fn open_validated(
        root: &str,
        locator: &str,
        expected: &ExpectedMediaSource,
    ) -> Result<(File, Vec<File>), AuthorityFailure> {
        let locator = ExportLocator::parse(locator).map_err(|_| AuthorityFailure::Refused)?;
        let root_path = Path::new(root);
        if !root_path.is_absolute() || !volume_is_local_ntfs(root_path) {
            return Err(AuthorityFailure::Refused);
        }
        let mut held: Vec<File> = Vec::new();
        let mut current = PathBuf::from(root);
        held.push(open_directory(&current)?);
        let components: Vec<&str> = locator.as_str().split('\\').collect();
        for component in &components[..components.len() - 1] {
            current.push(component);
            held.push(open_directory(&current)?);
        }
        current.push(components[components.len() - 1]);
        let file = open_leaf(&current)?;
        let metadata = file.metadata().map_err(|_| AuthorityFailure::Refused)?;
        if !metadata.is_file() {
            return Err(AuthorityFailure::Refused);
        }
        let (volume_serial, file_id, link_count) =
            file_identity(&file).ok_or(AuthorityFailure::Refused)?;
        if volume_serial.to_string() != expected.identity_volume_serial
            || file_id.to_string() != expected.identity_file_id
        {
            return Err(AuthorityFailure::Changed);
        }
        // A4: ambiguous multi-link ownership refuses content reads.
        if link_count != 1 {
            return Err(AuthorityFailure::Refused);
        }
        if metadata.len() != expected.byte_size {
            return Err(AuthorityFailure::Changed);
        }
        if last_modified_ns(&file) != Some(expected.modified_at_ns) {
            return Err(AuthorityFailure::Changed);
        }
        Ok((file, held))
    }

    pub(super) fn read_range(
        root: &str,
        locator: &str,
        expected: &ExpectedMediaSource,
        start: u64,
        max_len: usize,
    ) -> Result<Vec<u8>, AuthorityFailure> {
        let (mut file, _held) = open_validated(root, locator, expected)?;
        file.seek(SeekFrom::Start(start))
            .map_err(|_| AuthorityFailure::Changed)?;
        let mut buffer = vec![0u8; max_len];
        let mut read = 0usize;
        while read < max_len {
            match file.read(&mut buffer[read..]) {
                Ok(0) => break,
                Ok(count) => read += count,
                Err(_) => return Err(AuthorityFailure::Changed),
            }
        }
        buffer.truncate(read);
        Ok(buffer)
    }

    #[cfg(test)]
    pub(super) fn identity_of(path: &Path) -> Option<(String, String, i64)> {
        let file = OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
            .ok()?;
        let (volume, id, _links) = file_identity(&file)?;
        Some((volume.to_string(), id.to_string(), last_modified_ns(&file)?))
    }
}

fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_fingerprint(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn bounded_json(value: Option<Value>) -> Result<Value, AppError> {
    if value
        .as_ref()
        .and_then(|inner| serde_json::to_vec(inner).ok())
        .is_none_or(|bytes| bytes.len() > MAX_REQUEST_BYTES)
    {
        return Err(invalid_request());
    }
    Ok(value.expect("bounded_json rejects None"))
}

pub(crate) fn decode_create_session_request(
    value: Option<Value>,
) -> Result<CreateSessionRequest, AppError> {
    let request: CreateSessionRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.association_id)
        || !valid_fingerprint(&request.expected_fingerprint)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

fn decode_stop_session_request(value: Option<Value>) -> Result<StopSessionRequest, AppError> {
    let request: StopSessionRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != COMMAND_SCHEMA_VERSION || !valid_opaque_id(&request.session_id) {
        return Err(invalid_request());
    }
    Ok(request)
}

fn decode_grant_request(value: Option<Value>) -> Result<ScanRootGrantRequest, AppError> {
    let request: ScanRootGrantRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != COMMAND_SCHEMA_VERSION || !valid_opaque_id(&request.scan_root_id) {
        return Err(invalid_request());
    }
    Ok(request)
}

#[cfg(any(feature = "media-playback", test))]
fn has_usable_media_read_grant(granted_at_ms: Option<i64>) -> bool {
    granted_at_ms.is_some_and(|timestamp| timestamp > 0)
}

pub(crate) fn handle_grant_scan_root_media_read(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<MediaGrantResponse> {
    commands.execute("grant_scan_root_media_read", || {
        let request = decode_grant_request(request)?;
        service.grant_media_read(request, now_ms)
    })
}

pub(crate) fn handle_revoke_scan_root_media_read(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<MediaGrantResponse> {
    commands.execute("revoke_scan_root_media_read", || {
        let request = decode_grant_request(request)?;
        service.revoke_media_read(request)
    })
}

pub(crate) fn handle_stop_export_playback_session(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<StopSessionResponse> {
    commands.execute("stop_export_playback_session", || {
        let request = decode_stop_session_request(request)?;
        service.stop_session(request)
    })
}

/// Adapt a Tauri protocol request into the pure serve core and build the
/// response. Called only from the registered handler in `lib.rs`.
pub(crate) fn respond_to_protocol_request(
    service: &Service,
    request: &tauri::http::Request<Vec<u8>>,
    now_ms: u64,
    webview_label: &str,
) -> tauri::http::Response<Vec<u8>> {
    let uri = request.uri();
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(ToOwned::to_owned)
    };
    let input = MediaProtocolRequest {
        webview_label: webview_label.to_owned(),
        method: request.method().as_str().to_owned(),
        scheme: uri.scheme_str().unwrap_or_default().to_owned(),
        host: uri.host().map(ToOwned::to_owned),
        path: uri.path().to_owned(),
        query: uri.query().map(ToOwned::to_owned),
        range: header("range"),
        origin: header("origin"),
    };
    let response = service.serve(&input, now_ms);
    let mut builder = tauri::http::Response::builder().status(response.status);
    for (name, value) in &response.headers {
        builder = builder.header(name.as_str(), value.as_str());
    }
    builder
        .body(response.body)
        .expect("static protocol response parts are valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav_prefix() -> Vec<u8> {
        // RIFF/WAVE + fmt (PCM, mono, 44100 Hz, 16-bit) + data header.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&36u32.to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // channels
        bytes.extend_from_slice(&44_100u32.to_le_bytes());
        bytes.extend_from_slice(&88_200u32.to_le_bytes()); // byte rate
        bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
        bytes.extend_from_slice(&16u16.to_le_bytes()); // bits
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes
    }

    #[test]
    fn sniffing_accepts_each_supported_variant_and_refuses_mismatches() {
        assert_eq!(
            sniff_media_format(&wav_prefix(), ExportFormat::Wav),
            Ok(ExportFormat::Wav)
        );
        // MP3 frame sync: sync bits, MPEG1 Layer III, 128 kbps, 44.1 kHz.
        assert_eq!(
            sniff_media_format(&[0xFF, 0xFB, 0x90, 0x00], ExportFormat::Mp3),
            Ok(ExportFormat::Mp3)
        );
        // ID3v2.4 header.
        assert_eq!(
            sniff_media_format(b"ID3\x04\x00\x00\x00\x00\x00\x00tail", ExportFormat::Mp3),
            Ok(ExportFormat::Mp3)
        );
        // FLAC STREAMINFO block (34 bytes, type 0).
        let mut flac = b"fLaC".to_vec();
        flac.extend_from_slice(&[0x00, 0x00, 0x00, 0x22]);
        flac.extend_from_slice(&[0u8; 34]);
        assert_eq!(
            sniff_media_format(&flac, ExportFormat::Flac),
            Ok(ExportFormat::Flac)
        );

        // Cross-format mismatches refuse.
        assert!(sniff_media_format(&wav_prefix(), ExportFormat::Mp3).is_err());
        assert!(sniff_media_format(&wav_prefix(), ExportFormat::Flac).is_err());
        assert!(sniff_media_format(&[0xFF, 0xFB, 0x90, 0x00], ExportFormat::Wav).is_err());
        assert!(sniff_media_format(&flac, ExportFormat::Mp3).is_err());

        // Truncated / malformed variants refuse.
        assert!(sniff_media_format(b"RIFF", ExportFormat::Wav).is_err());
        assert!(sniff_media_format(b"", ExportFormat::Mp3).is_err());
        assert!(sniff_media_format(b"not audio at all........", ExportFormat::Flac).is_err());
        let mut bad_flac = b"fLaC".to_vec();
        bad_flac.extend_from_slice(&[0x01, 0x00, 0x00, 0x22]); // type 1 first block
        assert!(sniff_media_format(&bad_flac, ExportFormat::Flac).is_err());
        let reserved_frame = [0xFF, 0xEB, 0x90, 0x00]; // reserved MPEG version bits
        assert!(sniff_media_format(&reserved_frame, ExportFormat::Mp3).is_err());
        let free_bitrate = [0xFF, 0xFB, 0x00, 0x00]; // bitrate index 0
        assert!(sniff_media_format(&free_bitrate, ExportFormat::Mp3).is_err());
    }

    #[test]
    fn sniffing_refuses_truncated_flac_streaminfo_header() {
        let mut header_only = b"fLaC".to_vec();
        header_only.extend_from_slice(&[0x00, 0x00, 0x00, 0x22]);
        assert!(
            sniff_media_format(&header_only, ExportFormat::Flac).is_err(),
            "declared STREAMINFO without its 34-byte body must refuse"
        );
        let mut one_byte_short = header_only;
        one_byte_short.extend_from_slice(&[0u8; 33]);
        assert!(
            sniff_media_format(&one_byte_short, ExportFormat::Flac).is_err(),
            "a partial STREAMINFO body must refuse"
        );
    }

    #[test]
    fn sniffing_refuses_non_pcm_wav_and_bad_fmt_bounds() {
        let mut float_wav = wav_prefix();
        float_wav[20] = 3; // IEEE float format tag
        float_wav[21] = 0;
        assert!(sniff_media_format(&float_wav, ExportFormat::Wav).is_err());

        let mut zero_channels = wav_prefix();
        zero_channels[22] = 0;
        zero_channels[23] = 0;
        assert!(sniff_media_format(&zero_channels, ExportFormat::Wav).is_err());

        let mut bad_align = wav_prefix();
        bad_align[32] = 9; // block align != channels * bytes-per-sample
        assert!(sniff_media_format(&bad_align, ExportFormat::Wav).is_err());

        let mut huge_chunk = wav_prefix();
        huge_chunk[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(sniff_media_format(&huge_chunk, ExportFormat::Wav).is_err());

        let mut overrunning_fmt = wav_prefix();
        overrunning_fmt[16..20].copy_from_slice(&1000u32.to_le_bytes());
        assert!(sniff_media_format(&overrunning_fmt, ExportFormat::Wav).is_err());
    }

    #[test]
    fn range_parser_follows_single_range_semantics() {
        assert_eq!(parse_media_range("bytes=0-9", 100), Ok((0, 9)));
        assert_eq!(parse_media_range("bytes=10-", 100), Ok((10, 99)));
        assert_eq!(parse_media_range("bytes=-25", 100), Ok((75, 99)));
        assert_eq!(parse_media_range("bytes=-250", 100), Ok((0, 99)));
        assert_eq!(parse_media_range("bytes=90-999", 100), Ok((90, 99)));
        assert_eq!(parse_media_range("Bytes=0-0", 100), Ok((0, 0)));
        // Invalid / overflowing / multi-range refuse.
        for bad in [
            "bytes=100-",
            "bytes=50-40",
            "bytes=-0",
            "bytes=0-9,20-29",
            "bytes=99999999999999999999999-",
            "bytes=-",
            "bytes=1 -2",
            "items=0-9",
            "bytes=abc-def",
            "bytes=0-9-12",
            "",
        ] {
            assert!(
                parse_media_range(bad, 100).is_err(),
                "expected refusal: {bad}"
            );
        }
        assert!(parse_media_range("bytes=0-", 0).is_err());
    }

    fn protocol_request(query: Option<String>) -> MediaProtocolRequest {
        MediaProtocolRequest {
            webview_label: WINDOW_LABEL.into(),
            method: "GET".into(),
            scheme: "http".into(),
            host: Some(MEDIA_HOST.into()),
            path: MEDIA_PATH.into(),
            query,
            range: None,
            origin: Some("http://tauri.localhost".into()),
        }
    }

    #[test]
    fn route_parser_accepts_only_query_token_transport() {
        let token = "a".repeat(64);
        // The one approved shape.
        assert_eq!(
            parse_media_route(&protocol_request(Some(format!("token={token}")))),
            Ok(token.clone())
        );
        // Token in the path is never the transport.
        let mut in_path = protocol_request(Some("token=".to_owned() + &token));
        in_path.path = format!("/{token}");
        assert!(parse_media_route(&in_path).is_err());
        let mut nested = protocol_request(Some(format!("token={token}")));
        nested.path = "/play/extra".into();
        assert!(parse_media_route(&nested).is_err());
        // Encoded separators never equal the exact path.
        let mut encoded = protocol_request(Some(format!("token={token}")));
        encoded.path = "/play%2f..%2fsecret".into();
        assert!(parse_media_route(&encoded).is_err());
        // Extra, duplicate, or missing query parameters refuse.
        assert!(parse_media_route(&protocol_request(Some(format!("token={token}&x=1")))).is_err());
        assert!(
            parse_media_route(&protocol_request(Some(format!(
                "token={token}&token={token}"
            ))))
            .is_err()
        );
        assert!(parse_media_route(&protocol_request(Some("x=1".into()))).is_err());
        assert!(parse_media_route(&protocol_request(None)).is_err());
        assert!(
            parse_media_route(&protocol_request(Some(format!(
                "token={}&",
                "g".repeat(64)
            ))))
            .is_err()
        );
        // Wrong host / scheme refuse.
        let mut wrong_host = protocol_request(Some(format!("token={token}")));
        wrong_host.host = Some("evil.localhost".into());
        assert!(parse_media_route(&wrong_host).is_err());
        let mut wrong_scheme = protocol_request(Some(format!("token={token}")));
        wrong_scheme.scheme = "https".into();
        assert!(parse_media_route(&wrong_scheme).is_err());
        // Foreign origin refuses before session lookup.
        let mut foreign = protocol_request(Some(format!("token={token}")));
        foreign.origin = Some("https://evil.example".into());
        assert!(matches!(
            parse_media_route(&foreign),
            Err(RouteRejection::Forbidden)
        ));
        // Development origin is allowed.
        let mut dev = protocol_request(Some(format!("token={token}")));
        dev.origin = Some("http://127.0.0.1:1420".into());
        assert!(parse_media_route(&dev).is_ok());
        // The capability is bound to the main window's webview label.
        let mut foreign_window = protocol_request(Some(format!("token={token}")));
        foreign_window.webview_label = "other-window".into();
        assert!(parse_media_route(&foreign_window).is_err());
        // Non-Windows scheme form parses identically.
        let mut alt = protocol_request(Some(format!("token={token}")));
        alt.scheme = MEDIA_SCHEME.into();
        alt.host = Some("localhost".into());
        assert!(parse_media_route(&alt).is_ok());
    }

    #[test]
    fn tokens_are_fixed_shape_and_distinct() {
        let first = new_token();
        let second = new_token();
        assert!(valid_token(&first));
        assert!(valid_token(&second));
        assert_ne!(first, second);
        assert!(!valid_token(&first[..63]));
        assert!(constant_time_eq(first.as_bytes(), first.as_bytes()));
        assert!(!constant_time_eq(first.as_bytes(), second.as_bytes()));
    }

    #[test]
    fn strict_decoders_reject_paths_and_extended_fields() {
        let service_db = |request: Option<Value>| decode_create_session_request(request).is_err();
        assert!(service_db(Some(serde_json::json!({
            "schemaVersion": 1, "associationId": "assoc-1",
            "expectedFingerprint": "0".repeat(64), "path": "C:\\music\\bounce.wav"
        }))));
        assert!(service_db(Some(serde_json::json!({
            "schemaVersion": 2, "associationId": "assoc-1",
            "expectedFingerprint": "0".repeat(64)
        }))));
        assert!(service_db(Some(serde_json::json!({
            "schemaVersion": 1, "associationId": "assoc/1",
            "expectedFingerprint": "0".repeat(64)
        }))));
        assert!(service_db(Some(serde_json::json!({
            "schemaVersion": 1, "associationId": "assoc-1",
            "expectedFingerprint": "ZZZ"
        }))));
        assert!(service_db(None));
    }

    #[test]
    fn playback_grant_requires_a_positive_stored_timestamp() {
        assert!(!has_usable_media_read_grant(None));
        assert!(!has_usable_media_read_grant(Some(0)));
        assert!(!has_usable_media_read_grant(Some(-1)));
        assert!(has_usable_media_read_grant(Some(1)));
    }

    /// Error extraction without requiring `Debug` on the token-bearing
    /// success value (mediaSrc carries the session token).
    fn expect_create_error(result: Result<CreateSessionResponse, AppError>) -> AppError {
        match result {
            Ok(_) => panic!("expected playback refusal"),
            Err(error) => error,
        }
    }

    #[cfg(all(windows, feature = "media-playback"))]
    mod integration {
        use super::*;
        use fruitboard_storage::{
            ExportFormat, ExportObservation, LibraryQuery, ScanKind, ScanObservation,
        };
        use std::fs;
        use std::path::{Path, PathBuf};

        const NOW_MS: u64 = 1_700_000_000_000;

        struct TestDirectory(PathBuf);

        impl TestDirectory {
            fn new() -> Self {
                let directory = std::env::temp_dir().join(format!(
                    "fruitboard-media-playback-{}",
                    uuid::Uuid::now_v7()
                ));
                fs::create_dir_all(&directory).expect("test directory creates");
                Self(directory)
            }
            fn path(&self) -> &Path {
                &self.0
            }
        }

        impl Drop for TestDirectory {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }

        struct Fixture {
            _directory: TestDirectory,
            database: Arc<Mutex<Database>>,
            service: Service,
            root_id: String,
            association_id: String,
            fingerprint: String,
            file_path: PathBuf,
            wav_bytes: Vec<u8>,
        }

        fn synthetic_wav(data_bytes: usize) -> Vec<u8> {
            let mut bytes = wav_prefix();
            let riff_size = (36 + data_bytes) as u32;
            bytes[4..8].copy_from_slice(&riff_size.to_le_bytes());
            let data_header = bytes.len() - 4;
            bytes[data_header..].copy_from_slice(&(data_bytes as u32).to_le_bytes());
            bytes.extend_from_slice(&vec![0u8; data_bytes]);
            bytes
        }

        struct SeedOptions {
            declared_byte_size: Option<u64>,
            ambiguous_hardlink: bool,
        }

        fn seed(bytes: &[u8], options: SeedOptions) -> Fixture {
            let directory = TestDirectory::new();
            let root_dir = directory.path().join("root");
            fs::create_dir_all(root_dir.join("Albums")).expect("root tree creates");
            let file_path = root_dir.join("Albums").join("Song.wav");
            fs::write(&file_path, bytes).expect("synthetic export writes");
            if options.ambiguous_hardlink {
                fs::hard_link(&file_path, root_dir.join("Albums").join("Alias.wav"))
                    .expect("synthetic hardlink creates");
            }
            let (volume, identity, modified_ns) =
                windows_authority::identity_of(&file_path).expect("real file identity");
            let real_size = fs::metadata(&file_path).expect("metadata").len();

            let database = Arc::new(Mutex::new(
                Database::open(&directory.path().join("app")).expect("database opens"),
            ));
            let (root_id, association_id, fingerprint) = {
                let mut guard = database.lock().unwrap();
                let root = guard
                    .add_scan_root("Projects", root_dir.to_string_lossy().as_ref())
                    .expect("root inserts");
                guard.begin_scan_session("media-session", 1).unwrap();
                guard.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
                let lease = guard
                    .lease_next_scan("media-session", 3, 100)
                    .unwrap()
                    .unwrap();
                guard
                    .begin_scan_staging(
                        &lease.run.id,
                        &lease.run.session_id,
                        &lease.run.lease_token,
                        4,
                    )
                    .unwrap();
                guard
                    .stage_scan_observations(
                        &lease.run.id,
                        &lease.run.session_id,
                        &lease.run.lease_token,
                        5,
                        &[ScanObservation {
                            locator_key: "v1:s:Albums/s:Song.flp".to_owned(),
                            relative_path: r"Albums\Song.flp".to_owned(),
                            byte_size: 10,
                            modified_at_ns: 1_000_000_000,
                            identity: None,
                        }],
                    )
                    .unwrap();
                guard
                    .publish_scan_run(
                        &lease.run.id,
                        &lease.run.session_id,
                        &lease.run.lease_token,
                        6,
                    )
                    .unwrap();
                let project_file_id = guard
                    .query_library(&LibraryQuery {
                        scan_root_id: root.id.clone(),
                        page_size: 10,
                        cursor: None,
                        snapshot: None,
                    })
                    .unwrap()
                    .locations
                    .remove(0)
                    .project_file_id;
                guard
                    .apply_export_enumeration(
                        &root.id,
                        &[ExportObservation {
                            locator: r"Albums\Song.wav".to_owned(),
                            locator_key: "v1:s:Albums/s:Song.wav".to_owned(),
                            display_filename: "Song.wav".to_owned(),
                            format: ExportFormat::Wav,
                            byte_size: options.declared_byte_size.unwrap_or(real_size),
                            modified_at_ns: modified_ns,
                            identity_volume_serial: volume,
                            identity_file_id: identity,
                            hardlink_count: Some(if options.ambiguous_hardlink { 2 } else { 1 }),
                            ambiguous_hardlink: options.ambiguous_hardlink,
                        }],
                        7,
                    )
                    .unwrap();
                guard.recompute_export_associations(8).unwrap();
                let seeded = guard
                    .list_project_export_associations(&project_file_id, 10, None)
                    .unwrap()
                    .items
                    .remove(0);
                let confirmed = guard
                    .confirm_export_association(&seeded.id, &seeded.fingerprint, 9)
                    .unwrap();
                let fingerprint = confirmed.fingerprint.clone();
                (root.id, seeded.id, fingerprint)
            };
            Fixture {
                service: Service::new(database.clone()),
                database,
                _directory: directory,
                root_id,
                association_id,
                fingerprint,
                file_path,
                wav_bytes: bytes.to_vec(),
            }
        }

        fn seed_wav(data_bytes: usize) -> Fixture {
            seed(
                &synthetic_wav(data_bytes),
                SeedOptions {
                    declared_byte_size: None,
                    ambiguous_hardlink: false,
                },
            )
        }

        fn grant(fixture: &Fixture) {
            fixture
                .service
                .grant_media_read(
                    ScanRootGrantRequest {
                        schema_version: 1,
                        scan_root_id: fixture.root_id.clone(),
                    },
                    NOW_MS,
                )
                .expect("grant records");
        }

        fn create(fixture: &Fixture) -> CreateSessionResponse {
            fixture
                .service
                .create_session(
                    CreateSessionRequest {
                        schema_version: 1,
                        association_id: fixture.association_id.clone(),
                        expected_fingerprint: fixture.fingerprint.clone(),
                    },
                    NOW_MS,
                )
                .expect("session mints")
        }

        fn token_from(media_src: &str) -> String {
            let (path, query) = media_src.split_once('?').expect("media URL has a query");
            assert_eq!(path, format!("http://{MEDIA_HOST}/play"));
            query
                .strip_prefix("token=")
                .expect("token query")
                .to_owned()
        }

        fn serve_token(
            fixture: &Fixture,
            token: &str,
            range: Option<&str>,
            now_ms: u64,
        ) -> MediaProtocolResponse {
            let mut request = protocol_request(Some(format!("token={token}")));
            request.range = range.map(ToOwned::to_owned);
            fixture.service.serve(&request, now_ms)
        }

        fn header<'a>(response: &'a MediaProtocolResponse, name: &str) -> Option<&'a str> {
            response
                .headers
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.as_str())
        }

        #[test]
        fn grant_gates_activation_then_ranges_stream_and_stop_revokes() {
            let fixture = seed_wav(64);

            // No media-read grant: scanner config + confirmation never suffice.
            let refused = fixture.service.create_session(
                CreateSessionRequest {
                    schema_version: 1,
                    association_id: fixture.association_id.clone(),
                    expected_fingerprint: fixture.fingerprint.clone(),
                },
                NOW_MS,
            );
            let error = expect_create_error(refused);
            assert_eq!(error.user().code, ErrorCode::AccessDenied);
            assert_eq!(
                error.diagnostic().diagnostic_code,
                DiagnosticCode::MediaReadGrantRequired
            );

            grant(&fixture);
            let session = create(&fixture);
            assert_eq!(session.format, "wav");
            assert_eq!(session.expires_at_ms, NOW_MS + SESSION_TTL_MS);
            let token = token_from(&session.media_src);
            assert!(valid_token(&token));

            // Full GET of a small confirmed export.
            let full = serve_token(&fixture, &token, None, NOW_MS + 1);
            assert_eq!(full.status, 200);
            assert_eq!(header(&full, "Content-Type"), Some("audio/wav"));
            assert_eq!(header(&full, "Cache-Control"), Some("no-store"));
            assert_eq!(header(&full, "X-Content-Type-Options"), Some("nosniff"));
            assert_eq!(
                header(&full, "Access-Control-Allow-Origin"),
                Some("http://tauri.localhost")
            );
            assert_eq!(full.body, fixture.wav_bytes);

            // Ordinary single range (seek).
            let ranged = serve_token(&fixture, &token, Some("bytes=12-19"), NOW_MS + 2);
            assert_eq!(ranged.status, 206);
            let expected_range = format!("bytes 12-19/{}", fixture.wav_bytes.len());
            assert_eq!(
                header(&ranged, "Content-Range"),
                Some(expected_range.as_str())
            );
            assert_eq!(ranged.body, fixture.wav_bytes[12..20]);

            // HEAD mirrors headers with no body.
            let mut head_request = protocol_request(Some(format!("token={token}")));
            head_request.method = "HEAD".into();
            let head = fixture.service.serve(&head_request, NOW_MS + 3);
            assert_eq!(head.status, 200);
            assert!(head.body.is_empty());
            assert_eq!(
                header(&head, "Content-Length"),
                Some(fixture.wav_bytes.len().to_string().as_str())
            );

            // Invalid range is a fixed 416; the session stays live.
            let invalid = serve_token(&fixture, &token, Some("bytes=99999-"), NOW_MS + 4);
            assert_eq!(invalid.status, 416);
            assert_eq!(invalid.body, RANGE_ERROR_BODY);

            // Stop revokes; the same token is refused afterwards.
            let stopped = fixture
                .service
                .stop_session(StopSessionRequest {
                    schema_version: 1,
                    session_id: session.session_id.clone(),
                })
                .expect("stop succeeds");
            assert!(stopped.revoked);
            assert_eq!(serve_token(&fixture, &token, None, NOW_MS + 5).status, 404);
        }

        #[test]
        fn expiry_and_replacement_mint_revoke_prior_tokens() {
            let fixture = seed_wav(32);
            grant(&fixture);
            let first = create(&fixture);
            let first_token = token_from(&first.media_src);

            let expired = serve_token(&fixture, &first_token, None, NOW_MS + SESSION_TTL_MS + 1);
            assert_eq!(expired.status, 410);
            assert_eq!(
                serve_token(&fixture, &first_token, None, NOW_MS + 2).status,
                404
            );

            let second = create(&fixture);
            let second_token = token_from(&second.media_src);
            let third = create(&fixture);
            let third_token = token_from(&third.media_src);
            // Minting a replacement revokes the previous session (one stream).
            assert_eq!(
                serve_token(&fixture, &second_token, None, NOW_MS + 3).status,
                404
            );
            assert_eq!(
                serve_token(&fixture, &third_token, None, NOW_MS + 4).status,
                200
            );
        }

        #[test]
        fn grant_revocation_blocks_the_next_request() {
            let fixture = seed_wav(32);
            grant(&fixture);
            let session = create(&fixture);
            let token = token_from(&session.media_src);
            assert_eq!(serve_token(&fixture, &token, None, NOW_MS + 1).status, 200);

            fixture
                .service
                .revoke_media_read(ScanRootGrantRequest {
                    schema_version: 1,
                    scan_root_id: fixture.root_id.clone(),
                })
                .expect("revoke succeeds");
            assert_eq!(serve_token(&fixture, &token, None, NOW_MS + 2).status, 404);
        }

        #[test]
        fn malformed_content_and_oversized_claims_refuse_activation() {
            let malformed = seed(
                b"this is plain text, definitely not a wav container",
                SeedOptions {
                    declared_byte_size: None,
                    ambiguous_hardlink: false,
                },
            );
            grant(&malformed);
            let error = expect_create_error(malformed.service.create_session(
                CreateSessionRequest {
                    schema_version: 1,
                    association_id: malformed.association_id.clone(),
                    expected_fingerprint: malformed.fingerprint.clone(),
                },
                NOW_MS,
            ));
            assert_eq!(error.user().code, ErrorCode::Unsupported);
            assert_eq!(
                error.diagnostic().diagnostic_code,
                DiagnosticCode::MediaFormatUnsupported
            );

            let oversized = seed(
                &synthetic_wav(16),
                SeedOptions {
                    declared_byte_size: Some(MAX_MEDIA_FILE_BYTES + 1),
                    ambiguous_hardlink: false,
                },
            );
            grant(&oversized);
            let error = expect_create_error(oversized.service.create_session(
                CreateSessionRequest {
                    schema_version: 1,
                    association_id: oversized.association_id.clone(),
                    expected_fingerprint: oversized.fingerprint.clone(),
                },
                NOW_MS,
            ));
            assert_eq!(error.user().code, ErrorCode::ResourceLimit);
            assert_eq!(
                error.diagnostic().diagnostic_code,
                DiagnosticCode::MediaFileTooLarge
            );
        }

        #[test]
        fn ambiguous_hardlinks_refuse_activation() {
            let fixture = seed(
                &synthetic_wav(16),
                SeedOptions {
                    declared_byte_size: None,
                    ambiguous_hardlink: true,
                },
            );
            grant(&fixture);
            let error = expect_create_error(fixture.service.create_session(
                CreateSessionRequest {
                    schema_version: 1,
                    association_id: fixture.association_id.clone(),
                    expected_fingerprint: fixture.fingerprint.clone(),
                },
                NOW_MS,
            ));
            assert_eq!(error.user().code, ErrorCode::AccessDenied);
            assert_eq!(
                error.diagnostic().diagnostic_code,
                DiagnosticCode::MediaNotConfirmed
            );
        }

        #[test]
        fn source_change_after_activation_revokes_playback() {
            let fixture = seed_wav(32);
            grant(&fixture);
            let session = create(&fixture);
            let token = token_from(&session.media_src);
            assert_eq!(serve_token(&fixture, &token, None, NOW_MS + 1).status, 200);

            // External writer replaces the bytes (different size/mtime).
            let mut changed = fixture.wav_bytes.clone();
            changed.extend_from_slice(&[7u8; 16]);
            fs::write(&fixture.file_path, &changed).expect("external write succeeds");

            let after = serve_token(&fixture, &token, None, NOW_MS + 2);
            assert_eq!(after.status, 404);
            assert_eq!(after.body, ERROR_BODY);
        }

        #[test]
        fn head_request_is_fenced_by_source_authority_and_revokes_on_change() {
            let fixture = seed_wav(32);
            grant(&fixture);
            let session = create(&fixture);
            let token = token_from(&session.media_src);
            let mut head_request = protocol_request(Some(format!("token={token}")));
            head_request.method = "HEAD".into();
            let before = fixture.service.serve(&head_request, NOW_MS + 1);
            assert_eq!(before.status, 200);
            assert!(before.body.is_empty());

            let mut changed = fixture.wav_bytes.clone();
            changed.extend_from_slice(&[7u8; 16]);
            fs::write(&fixture.file_path, &changed).expect("external write succeeds");

            let after = fixture.service.serve(&head_request, NOW_MS + 2);
            assert_eq!(after.status, 404);
            assert_eq!(after.body, ERROR_BODY);
            assert_eq!(serve_token(&fixture, &token, None, NOW_MS + 3).status, 404);
        }

        #[test]
        fn read_sharing_handle_does_not_block_concurrent_writers() {
            use std::os::windows::fs::OpenOptionsExt;
            let fixture = seed_wav(32);
            grant(&fixture);
            let subject = fixture
                .database
                .lock()
                .unwrap()
                .load_export_playback_subject(&fixture.association_id)
                .unwrap();
            let expected = ExpectedMediaSource::from_subject(&subject).expect("subject resolves");
            let (_file, _held) =
                windows_authority::open_validated(&expected.root, &expected.locator, &expected)
                    .expect("authority opens the confirmed export");
            // While the authority holds the export, an ordinary writer can
            // still open it for writing (T-12 read-sharing).
            let writer = std::fs::OpenOptions::new()
                .write(true)
                .share_mode(0x7)
                .open(&fixture.file_path);
            assert!(writer.is_ok(), "concurrent writer must not be blocked");
            drop(writer);
            drop(_file);
            drop(_held);
        }

        #[test]
        fn large_file_full_request_is_bounded_and_ranged() {
            // One byte past the response cap: a full GET returns a bounded
            // 206 prefix, and a range past the cap streams the remainder.
            let data_bytes = MAX_RESPONSE_BYTES + 44;
            let fixture = seed_wav(data_bytes);
            grant(&fixture);
            let session = create(&fixture);
            let token = token_from(&session.media_src);
            let size = fixture.wav_bytes.len() as u64;

            let full = serve_token(&fixture, &token, None, NOW_MS + 1);
            assert_eq!(full.status, 206);
            assert_eq!(full.body.len(), MAX_RESPONSE_BYTES);
            assert_eq!(
                header(&full, "Content-Range"),
                Some(format!("bytes 0-{}/{size}", MAX_RESPONSE_BYTES - 1).as_str())
            );

            let tail_start = MAX_RESPONSE_BYTES as u64;
            let tail = serve_token(
                &fixture,
                &token,
                Some(&format!("bytes={tail_start}-")),
                NOW_MS + 2,
            );
            assert_eq!(tail.status, 206);
            assert_eq!(tail.body, fixture.wav_bytes[tail_start as usize..]);
        }
    }

    #[cfg(not(feature = "media-playback"))]
    #[test]
    fn default_feature_returns_fixed_disabled_envelopes() {
        let directory = std::env::temp_dir().join(format!(
            "fruitboard-media-disabled-{}",
            uuid::Uuid::now_v7()
        ));
        std::fs::create_dir_all(&directory).expect("test directory creates");
        let database = Arc::new(Mutex::new(
            Database::open(&directory).expect("database opens"),
        ));
        let service = Service::new(database);
        let error = expect_create_error(service.create_session(
            CreateSessionRequest {
                schema_version: 1,
                association_id: "association-1".into(),
                expected_fingerprint: "0".repeat(64),
            },
            1_000,
        ));
        assert_eq!(error.user().code, ErrorCode::Unavailable);
        assert_eq!(
            error.diagnostic().diagnostic_code,
            DiagnosticCode::MediaPlaybackDisabled
        );
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(not(feature = "media-playback"))]
    #[test]
    fn default_feature_revokes_a_saved_grant_but_refuses_new_ones() {
        let directory =
            std::env::temp_dir().join(format!("fruitboard-media-revoke-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&directory).expect("test directory creates");
        let database = Arc::new(Mutex::new(
            Database::open(&directory).expect("database opens"),
        ));
        // A grant recorded by a playback-enabled build must stay revocable
        // in this build; otherwise it can never be withdrawn here.
        let root_id = {
            let mut guard = database.lock().expect("database locks");
            let root = guard
                .add_scan_root("Projects", r"C:\Music\Projects")
                .expect("root inserts");
            guard
                .grant_scan_root_media_read(&root.id, 42)
                .expect("saved grant records");
            root.id
        };
        let service = Service::new(database.clone());
        let request = |scan_root_id: &str| ScanRootGrantRequest {
            schema_version: 1,
            scan_root_id: scan_root_id.to_owned(),
        };

        // Granting anew still refuses, and the saved grant is untouched.
        let grant_error = service
            .grant_media_read(request(&root_id), 1_000)
            .err()
            .expect("grant refuses without the playback feature");
        assert_eq!(grant_error.user().code, ErrorCode::Unavailable);
        assert_eq!(
            grant_error.diagnostic().diagnostic_code,
            DiagnosticCode::MediaPlaybackDisabled
        );
        {
            let guard = database.lock().expect("database locks");
            assert_eq!(
                guard.scan_root_media_grant(&root_id).expect("grant read"),
                Some(42)
            );
        }

        // Revoking always works: the grant row goes, the root stays, and a
        // second revoke is an idempotent no-op.
        let revoked = service
            .revoke_media_read(request(&root_id))
            .expect("revoke succeeds without the playback feature");
        assert_eq!(revoked.scan_root_id, root_id);
        assert!(!revoked.media_read_granted);
        assert_eq!(revoked.media_read_granted_at_ms, None);
        service
            .revoke_media_read(request(&root_id))
            .expect("second revoke is a no-op");
        {
            let guard = database.lock().expect("database locks");
            assert_eq!(
                guard.scan_root_media_grant(&root_id).expect("grant read"),
                None
            );
            assert_eq!(guard.list_scan_roots().expect("roots list").len(), 1);
        }

        // Unknown roots still refuse truthfully instead of pretending.
        let missing_error = service
            .revoke_media_read(request("missing-root"))
            .err()
            .expect("unknown root refuses");
        assert_eq!(missing_error.user().code, ErrorCode::NotFound);
        assert_eq!(
            missing_error.diagnostic().diagnostic_code,
            DiagnosticCode::UnknownScanRoot
        );

        let _ = std::fs::remove_dir_all(&directory);
    }
}
