use fruitboard_flp_parser::parse_bytes;
use serde_json::json;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parser-corpus")
            .join(name),
    )
    .unwrap()
}

#[test]
fn unknown_header_format_fails_closed_before_extracting_fields() {
    let mut bytes = fixture("FIX-FL2026-PATTERNS.flp");
    bytes[8..10].copy_from_slice(&1_u16.to_le_bytes());
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "failed", "{parsed}");
    assert_eq!(parsed["code"], "INVALID_HEADER", "{parsed}");
    assert_eq!(
        parsed["patternCount"]["reason"], "INVALID_HEADER",
        "{parsed}"
    );
}

#[test]
fn zero_header_format_remains_accepted() {
    let bytes = fixture("FIX-FL2026-PATTERNS.flp");
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "complete", "{parsed}");
    assert_eq!(parsed["savedVersion"]["value"], "26.1.0.5530");
    assert_eq!(parsed["patternCount"]["status"], "extracted");
    assert_eq!(parsed["patternCount"]["value"], json!(3));
}
