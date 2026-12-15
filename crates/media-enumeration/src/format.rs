//! Closed v1 audio candidate extension matrix (Phase 7, issue #503).

/// The only audio candidate formats enabled in Phase 7 v1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AudioExportFormat {
    Wav,
    Mp3,
    Flac,
}

impl AudioExportFormat {
    pub fn from_extension(extension: &str) -> Option<Self> {
        if extension.eq_ignore_ascii_case("wav") {
            Some(Self::Wav)
        } else if extension.eq_ignore_ascii_case("mp3") {
            Some(Self::Mp3)
        } else if extension.eq_ignore_ascii_case("flac") {
            Some(Self::Flac)
        } else {
            None
        }
    }

    pub fn from_filename(filename: &str) -> Option<Self> {
        let (_, extension) = filename.rsplit_once('.')?;
        Self::from_extension(extension)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wav => "wav",
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
        }
    }
}
