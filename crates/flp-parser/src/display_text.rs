//! Shared display-text safety checks for parser-visible labels.

// U+2065 has two explicit policies: automation and mixer labels reject it,
// while generator and wrapper labels allow it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum U2065Policy {
    Reject,
    Allow,
}

pub(crate) fn is_unsafe_display_text(text: &str, u2065_policy: U2065Policy) -> bool {
    text.chars()
        .any(|character| unsafe_display_character(character, u2065_policy))
}

fn unsafe_display_character(character: char, u2065_policy: U2065Policy) -> bool {
    character.is_control()
        || (character == '\u{2065}' && u2065_policy == U2065Policy::Reject)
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
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206f}'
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

#[cfg(test)]
mod tests {
    use super::{U2065Policy, unsafe_display_character};

    #[test]
    fn u2065_has_explicit_allow_and_reject_policies() {
        assert!(unsafe_display_character('\u{2065}', U2065Policy::Reject));
        assert!(!unsafe_display_character('\u{2065}', U2065Policy::Allow));
    }
}
