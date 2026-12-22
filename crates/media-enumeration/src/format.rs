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
        // This is a filename classifier, not a path parser. Reject path,
        // drive-relative, and alternate-stream syntax so a path suffix cannot
        // masquerade as an accepted filename at this public boundary.
        if filename.contains(['\\', '/', ':']) {
            return None;
        }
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

#[cfg(test)]
mod tests {
    use super::AudioExportFormat;

    #[test]
    fn from_filename_rejects_path_syntax() {
        assert_eq!(
            AudioExportFormat::from_filename("song.WAV"),
            Some(AudioExportFormat::Wav)
        );
        for value in [
            r"..\outside\song.wav",
            "../outside/song.wav",
            r"C:\outside\song.wav",
            r"C:song.wav",
            r"\\server\share\song.wav",
            "https://example.test/song.wav",
        ] {
            assert_eq!(
                AudioExportFormat::from_filename(value),
                None,
                "path-like input must not classify as a filename: {value:?}"
            );
        }
    }
}
