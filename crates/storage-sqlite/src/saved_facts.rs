//! SQL projection of saved facts for Board and Library. Keep raw snapshot
//! payload reads in the snapshot repository and field reads behind this seam.

// Board and Library ship without the optional parser dependency. The test
// below checks that this SQL allowlist agrees with the parser when enabled.
const FL21_BUILD: &str = "21.2.2.3914";
const FL21_PROFILE_ID: &str = "FL21";
const FL21_FIELDS: [&str; 5] = [
    "savedVersion",
    "baseTempoBpm",
    "channelCount",
    "channelNames",
    "sampleReferences",
];

/// SQL expressions accept only static field names and paths supplied by this
/// module. All callers join the current metadata snapshot as `ms`.
fn scoped(key: &str, value: String) -> String {
    if FL21_FIELDS.contains(&key) || key == "provenance" {
        return value;
    }
    // Either exact-build evidence or an FL21 marker is enough to restrict
    // the row. Scan object members to guard against duplicate keys (SQLite
    // and serde_json can resolve them differently).
    format!(
        "CASE WHEN NOT EXISTS (
            SELECT 1 FROM json_each(ms.payload_json) AS fact
            WHERE (fact.key = 'savedVersion' AND fact.value = '{FL21_BUILD}')
               OR CASE WHEN fact.key = 'provenance' AND fact.type = 'object' THEN EXISTS (
                    SELECT 1 FROM json_each(fact.value) AS marker
                    WHERE (marker.key = 'profileId' AND marker.value = '{FL21_PROFILE_ID}')
                       OR (marker.key = 'profileBuild' AND marker.value = '{FL21_BUILD}')
                  ) ELSE 0 END
        ) THEN {value} END"
    )
}

fn json_field(key: &str, suffix: &str) -> String {
    let path = format!("'$.{key}{suffix}'");
    let value = format!("json_extract(ms.payload_json, {path})");
    let kind = format!("json_type(ms.payload_json, {path})");
    // SQLite maps booleans to integers and oversized JSON integers to REAL.
    // Check both the JSON token and its SQLite representation before row.get.
    let valid = match (key, suffix) {
        ("baseTempoBpm", ".value") => {
            format!("{kind} IN ('integer', 'real') AND {value} BETWEEN 1 AND 999")
        }
        ("provenance", ".state") => format!(
            "{kind} = 'text' AND fb_valid_utf8({value}) AND {value} IN ('unverified-partial', 'promoted-profile')"
        ),
        ("projectCreatedLocal", ".value") => {
            format!("{kind} = 'text' AND fb_valid_utf8({value})")
        }
        (_, ".state" | ".status" | ".count.status") => format!(
            "{kind} = 'text' AND fb_valid_utf8({value}) AND {value} IN ('extracted', 'inferred', 'unavailable', 'unsupported')"
        ),
        _ => format!("{kind} = 'integer' AND typeof({value}) = 'integer'"),
    };
    format!("CASE WHEN {valid} THEN {value} END")
}

fn field(key: &str, suffix: &str) -> String {
    scoped(key, json_field(key, suffix))
}

fn extracted(key: &str, status_suffix: &str, value_suffix: &str) -> String {
    let status = json_field(key, status_suffix);
    let value = json_field(key, value_suffix);
    scoped(
        key,
        format!("CASE WHEN {status} = 'extracted' THEN {value} END"),
    )
}

pub(crate) fn creation_date() -> String {
    extracted("projectCreatedLocal", ".status", ".value")
}

pub(crate) fn board_tempo() -> String {
    extracted("baseTempoBpm", ".status", ".value")
}

pub(crate) fn board_time() -> String {
    extracted("flStudioTimeSpentMs", ".status", ".value")
}

/// Fixed column order shared by the row decoder and all Board/Library reads.
pub(crate) fn compact_columns() -> String {
    let tempo = extracted("baseTempoBpm", ".status", ".value");
    let tempo_status = field("baseTempoBpm", ".status");
    let channels = field("channelCount", "");
    let patterns = extracted("patterns", ".status", ".count");
    let patterns_status = field("patterns", ".status");
    let mixer = extracted("mixerInserts", ".count.status", ".count.value");
    let mixer_count_status = field("mixerInserts", ".count.status");
    let mixer_status = field("mixerInserts", ".status");
    let provenance = field("provenance", ".state");
    format!(
        "ms.outcome AS compact_outcome,
         {tempo} AS compact_tempo,
         {tempo_status} AS compact_tempo_status,
         {channels} AS compact_channels,
         {patterns} AS compact_patterns,
         {patterns_status} AS compact_patterns_status,
         {mixer} AS compact_mixer,
         COALESCE({mixer_count_status}, {mixer_status}) AS compact_mixer_status,
         {provenance} AS compact_provenance"
    )
}

#[cfg(all(test, feature = "parser-metadata"))]
#[test]
fn fl21_sql_scope_matches_parser_profile() {
    use fruitboard_flp_parser::promotion;
    assert_eq!(FL21_BUILD, promotion::FL21_BUILD);
    assert_eq!(FL21_PROFILE_ID, promotion::FL21_PROFILE_ID);
    assert_eq!(FL21_FIELDS, promotion::FL21_FIELDS);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use serde_json::json;

    struct CompactProjection {
        tempo: Option<f64>,
        tempo_status: Option<String>,
        channel_count: Option<i64>,
        pattern_count: Option<i64>,
        patterns_status: Option<String>,
        mixer_count: Option<i64>,
        mixer_status: Option<String>,
        provenance_state: Option<String>,
    }

    fn compact(payload: &str) -> CompactProjection {
        let connection = Connection::open_in_memory().unwrap();
        crate::publication::register_library_functions(&connection).unwrap();
        connection
            .execute_batch(
                "CREATE TEMP TABLE metadata_snapshot (
                     payload_json TEXT NOT NULL,
                     outcome TEXT NOT NULL
                 );",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO metadata_snapshot (payload_json, outcome) VALUES (?1, 'partial')",
                rusqlite::params![payload],
            )
            .unwrap();
        connection
            .query_row(
                &format!("SELECT {} FROM metadata_snapshot AS ms", compact_columns()),
                rusqlite::params![],
                |row| {
                    Ok(CompactProjection {
                        tempo: row.get(1)?,
                        tempo_status: row.get(2)?,
                        channel_count: row.get(3)?,
                        pattern_count: row.get(4)?,
                        patterns_status: row.get(5)?,
                        mixer_count: row.get(6)?,
                        mixer_status: row.get(7)?,
                        provenance_state: row.get(8)?,
                    })
                },
            )
            .unwrap()
    }

    #[test]
    fn compact_projection_rejects_statuses_and_provenance_outside_the_closed_sets() {
        let invalid = json!({
            "baseTempoBpm": {"status": "extracted\u{202e}", "value": 128.0},
            "channelCount": 4,
            "patterns": {"status": "private status", "count": 9},
            "mixerInserts": {"count": {"status": "extracted\n", "value": 2}},
            "provenance": {"state": "verified"}
        })
        .to_string();
        let projection = compact(&invalid);
        assert_eq!(projection.tempo, None);
        assert_eq!(projection.tempo_status, None);
        assert_eq!(projection.channel_count, Some(4));
        assert_eq!(projection.pattern_count, None);
        assert_eq!(projection.patterns_status, None);
        assert_eq!(projection.mixer_count, None);
        assert_eq!(projection.mixer_status, None);
        assert_eq!(projection.provenance_state, None);

        let valid = json!({
            "baseTempoBpm": {"status": "extracted", "value": 128.0},
            "channelCount": 4,
            "patterns": {"status": "unavailable", "count": 9},
            "mixerInserts": {"count": {"status": "unsupported", "value": 2}},
            "provenance": {"state": "promoted-profile"}
        })
        .to_string();
        let projection = compact(&valid);
        assert_eq!(projection.tempo, Some(128.0));
        assert_eq!(projection.tempo_status.as_deref(), Some("extracted"));
        assert_eq!(projection.channel_count, Some(4));
        assert_eq!(projection.pattern_count, None);
        assert_eq!(projection.patterns_status.as_deref(), Some("unavailable"));
        assert_eq!(projection.mixer_count, None);
        assert_eq!(projection.mixer_status.as_deref(), Some("unsupported"));
        assert_eq!(
            projection.provenance_state.as_deref(),
            Some("promoted-profile")
        );
    }
}
