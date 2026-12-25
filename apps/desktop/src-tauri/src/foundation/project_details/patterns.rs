//! Saved local display data; names never become parser/path/process authority.
use fruitboard_flp_parser::validation::{PatternSupport, SavedPatterns, validate_stored_patterns};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub(super) enum Summary {
    Available { count: usize, items: Vec<Pattern> },
    Unavailable { reason: &'static str },
    Unsupported { reason: &'static str },
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Pattern {
    pattern_id: u16,
    name: Name,
}
#[derive(Serialize)]
struct Name {
    status: &'static str,
    value: Option<String>,
}

// Reject Unicode Cc (control) and Cf (format) characters, plus U+2028/U+2029
// line and paragraph separators so stored pattern labels cannot spoof UI text.
fn unsafe_display_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{00ad}'
                | '\u{0600}'..='\u{0605}'
                | '\u{061c}'
                | '\u{06dd}'
                | '\u{070f}'
                | '\u{0890}'..='\u{0891}'
                | '\u{08e2}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{2029}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
                | '\u{fff9}'..='\u{fffb}'
                | '\u{110bd}'
                | '\u{110cd}'
                | '\u{13430}'..='\u{1343f}'
                | '\u{1bca0}'..='\u{1bca3}'
                | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0001}'
                | '\u{e0020}'..='\u{e007f}'
        )
}

pub(super) fn project(value: Option<&Value>, build: &str) -> Result<Summary, ()> {
    let Some(value) = value else {
        return Ok(Summary::Unsupported {
            reason: "not_saved",
        });
    };
    Ok(
        match validate_stored_patterns(value, build).map_err(|_| ())? {
            SavedPatterns::Unsupported(reason) => Summary::Unsupported {
                reason: match reason {
                    PatternSupport::NotAdvertised => "not_advertised",
                    PatternSupport::UnverifiedBuild => "unverified_build",
                },
            },
            SavedPatterns::Unavailable => Summary::Unavailable {
                reason: "no_stored_patterns",
            },
            SavedPatterns::Entries(items) => {
                let mut projected = Vec::with_capacity(items.len());
                for item in &items {
                    let name = match item.name() {
                        Some(value) => {
                            if value.chars().any(unsafe_display_character) {
                                return Err(());
                            }
                            Name {
                                status: "extracted",
                                value: Some(value.to_owned()),
                            }
                        }
                        None => Name {
                            status: "unavailable",
                            value: None,
                        },
                    };
                    projected.push(Pattern {
                        pattern_id: item.id(),
                        name,
                    });
                }
                Summary::Available {
                    count: projected.len(),
                    items: projected,
                }
            }
        },
    )
}
