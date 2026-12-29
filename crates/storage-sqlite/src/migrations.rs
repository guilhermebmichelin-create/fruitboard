use crate::{Result, StorageError};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};

pub(crate) const APPLICATION_ID: i64 = 0x46524244;
const LEDGER_TABLE_SQL: &str = "CREATE TABLE schema_migration (
                version INTEGER PRIMARY KEY CHECK (version > 0),
                name TEXT NOT NULL UNIQUE,
                sql TEXT NOT NULL
            ) STRICT;";
pub(crate) const MIGRATIONS: &[Migration] = &[
    Migration {
        name: "001_local_settings",
        sql: include_str!("../migrations/001_local_settings.sql"),
    },
    Migration {
        name: "002_scan_roots",
        sql: include_str!("../migrations/002_scan_roots.sql"),
    },
    Migration {
        name: "003_scan_execution",
        sql: include_str!("../migrations/003_scan_execution.sql"),
    },
    Migration {
        name: "004_scan_publication",
        sql: include_str!("../migrations/004_scan_publication.sql"),
    },
    Migration {
        name: "005_integration_contract",
        sql: include_str!("../migrations/005_integration_contract.sql"),
    },
    Migration {
        name: "006_scan_retry_candidates",
        sql: include_str!("../migrations/006_scan_retry_candidates.sql"),
    },
    Migration {
        name: "007_drive_virtual_root",
        sql: include_str!("../migrations/007_drive_virtual_root.sql"),
    },
    Migration {
        name: "008_scan_history_retention",
        sql: include_str!("../migrations/008_scan_history_retention.sql"),
    },
    Migration {
        name: "009_root_identity_lookup",
        sql: include_str!("../migrations/009_root_identity_lookup.sql"),
    },
    Migration {
        name: "010_parser_metadata",
        sql: include_str!("../migrations/010_parser_metadata.sql"),
    },
    Migration {
        name: "011_analysis_jobs",
        sql: include_str!("../migrations/011_analysis_jobs.sql"),
    },
    Migration {
        name: "012_board_workflow",
        sql: include_str!("../migrations/012_board_workflow.sql"),
    },
    Migration {
        name: "013_board_stage_configuration",
        sql: include_str!("../migrations/013_board_stage_configuration.sql"),
    },
    // Numbered 014 because #471 claimed 013 first (now landed); see the
    // header of 014_project_note.sql.
    Migration {
        name: "014_project_note",
        sql: include_str!("../migrations/014_project_note.sql"),
    },
    // Numbered 015 because open PR #472 claims 013; see the header of
    // 015_journal.sql.
    Migration {
        name: "015_journal",
        sql: include_str!("../migrations/015_journal.sql"),
    },
    // Numbered 016 because 013 is taken by #471 (merged), 014 by #475
    // (merged), and 015 by #480 (merged); see the header of
    // 016_project_tasks.sql. All predecessors have landed, so this is the
    // final ledger version 16 with no resequencing needed.
    Migration {
        name: "016_project_tasks",
        sql: include_str!("../migrations/016_project_tasks.sql"),
    },
    // NOTE: numbered 017 because 016 was claimed by #481 (landed as the
    // task migration); it stays last in this list so it applies
    // positionally after every migration already on main.
    Migration {
        name: "017_board_quick_fields",
        sql: include_str!("../migrations/017_board_quick_fields.sql"),
    },
    // Numbered 018: 016_project_tasks landed via #481 and 017 landed via
    // #472; see the header of 018_activity_timeline.sql. It stays last
    // positionally after 017.
    Migration {
        name: "018_activity_timeline",
        sql: include_str!("../migrations/018_activity_timeline.sql"),
    },
    // Numbered 019: origin/main held 001-018 and no open PR claimed a
    // migration when this was added; see the header of
    // 019_english_board_stage_names.sql. It stays last positionally after 018.
    Migration {
        name: "019_english_board_stage_names",
        sql: include_str!("../migrations/019_english_board_stage_names.sql"),
    },
    // Numbered 020: origin/main held 001-019 and no open PR claimed a
    // migration when this was added; see the header of
    // 020_export_enumeration.sql. It stays last positionally after 019.
    Migration {
        name: "020_export_enumeration",
        sql: include_str!("../migrations/020_export_enumeration.sql"),
    },
    // Numbered 021: origin/main held 001-020 after #510 and no open PR claimed
    // a migration when this was added; see the header of
    // 021_export_associations.sql. It stays last positionally after 020.
    Migration {
        name: "021_export_associations",
        sql: include_str!("../migrations/021_export_associations.sql"),
    },
    // Numbered 022: origin/main held 001-021 after #515 and no open PR claimed
    // a migration when this was added; see the header of
    // 022_export_association_confirmation.sql. It stays last positionally
    // after 021.
    Migration {
        name: "022_export_association_confirmation",
        sql: include_str!("../migrations/022_export_association_confirmation.sql"),
    },
    // Numbered 023: origin/main held 001-022 after #522 and no open PR claimed
    // a migration when this was added; see the header of
    // 023_scan_root_media_grant.sql. It stays last positionally after 022.
    Migration {
        name: "023_scan_root_media_grant",
        sql: include_str!("../migrations/023_scan_root_media_grant.sql"),
    },
    // Numbered 024: live origin/main held 001-023 after #527 and no open PR
    // held a migration when this was added; see the header of
    // 024_export_presence_since.sql. It stays last positionally after 023.
    Migration {
        name: "024_export_presence_since",
        sql: include_str!("../migrations/024_export_presence_since.sql"),
    },
    // Numbered 025: live origin/main held 001-024 after #527 and no open PR
    // held a migration when this slice was prepared; see the header of
    // 025_journal_history.sql. It stays last positionally after 024.
    Migration {
        name: "025_journal_history",
        sql: include_str!("../migrations/025_journal_history.sql"),
    },
    // Numbered 026: live origin/main held 001-024 and no open PR held a
    // migration when this slice was prepared; the parallel journal-deletion
    // slice claims 025, so this note-history migration uses 026 and stays
    // last positionally after 024 (and after 025 once that slice lands).
    Migration {
        name: "026_project_note_revision",
        sql: include_str!("../migrations/026_project_note_revision.sql"),
    },
    // Numbered 027: live origin/main held 001-024 and open PR #567 held 025,
    // open PR #566 held 026 when this slice was prepared on 2026-12-17; see
    // the header of 027_plugin_inventory.sql. It landed via #570 as ledger
    // version 27 after 025 and 026.
    Migration {
        name: "027_plugin_inventory",
        sql: include_str!("../migrations/027_plugin_inventory.sql"),
    },
    // Numbered 028: live origin/main held 001-027 after #570 landed (PR #570
    // had claimed 027 while this slice was prepared), so this rich-formatting
    // migration uses 028 and never collides with 027; see the header of
    // 028_project_note_rich_format.sql. It is ledger version 28 after 027.
    Migration {
        name: "028_project_note_rich_format",
        sql: include_str!("../migrations/028_project_note_rich_format.sql"),
    },
    Migration {
        name: "029_project_archive",
        sql: include_str!("../migrations/029_project_archive.sql"),
    },
    Migration {
        name: "030_project_note_fts",
        sql: include_str!("../migrations/030_project_note_fts.sql"),
    },
    Migration {
        name: "031_fl_studio_last_choice",
        sql: include_str!("../migrations/031_fl_studio_last_choice.sql"),
    },
    // Numbered 032 after checking live main (001-031) and open PR claims on
    // 2026-12-26; source-name changes now clear stale current metadata pointers.
    Migration {
        name: "032_metadata_source_name_invalidation",
        sql: include_str!("../migrations/032_metadata_source_name_invalidation.sql"),
    },
    // Numbered 033 after fetching live origin/main (001-032) and checking the
    // live open-PR list on 2026-12-26; no open PR claimed a migration.
    Migration {
        name: "033_release_albums",
        sql: include_str!("../migrations/033_release_albums.sql"),
    },
    Migration {
        name: "034_release_versions",
        sql: include_str!("../migrations/034_release_versions.sql"),
    },
    // Numbered 035 after checking main held 001-034 and no open PR claimed a
    // migration when this slice was prepared; see the header of
    // 035_release_audio_and_undo.sql. It stays last positionally after 034.
    Migration {
        name: "035_release_audio_and_undo",
        sql: include_str!("../migrations/035_release_audio_and_undo.sql"),
    },
    // Numbered 036 after checking main held 001-035 and no open PR claimed a
    // migration when this slice was prepared; see the header of
    // 036_project_manual_genre.sql. It stays last positionally after 035.
    Migration {
        name: "036_project_manual_genre",
        sql: include_str!("../migrations/036_project_manual_genre.sql"),
    },
    // Numbered 037 after checking live origin/main held 001-036 and the live
    // open PRs (#835, #836, docs-only) claimed no migration on 2026-12-28;
    // see the header of 037_release_notes_bound.sql. It stays last
    // positionally after 036.
    Migration {
        name: "037_release_notes_bound",
        sql: include_str!("../migrations/037_release_notes_bound.sql"),
    },
    // Numbered 038 because 037 is claimed by PR #837 (releases follow-up
    // step 6, liner-notes bound); see the header of
    // 038_release_covers.sql. It stays last positionally after 037.
    Migration {
        name: "038_release_covers",
        sql: include_str!("../migrations/038_release_covers.sql"),
    },
];

#[derive(Clone, Copy)]
pub(crate) struct Migration {
    pub(crate) name: &'static str,
    pub(crate) sql: &'static str,
}

pub(crate) fn version(connection: &Connection, migrations: &[Migration]) -> Result<usize> {
    let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > migrations.len() as i64 {
        return Err(StorageError::NewerSchema);
    }
    let application: i64 =
        connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
    if version == 0 {
        let tables: i64 = connection.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )?;
        if tables != 0 || application != 0 {
            return Err(StorageError::InvalidSchema);
        }
        return Ok(0);
    }
    if version < 0 || application != APPLICATION_ID {
        return Err(StorageError::InvalidSchema);
    }
    let expected_count = usize::try_from(version).map_err(|_| StorageError::InvalidSchema)?;
    let read_limit = i64::try_from(
        expected_count
            .checked_add(1)
            .ok_or(StorageError::InvalidSchema)?,
    )
    .map_err(|_| StorageError::InvalidSchema)?;
    validate_ledger_object(connection)?;
    let stored_count: i64 = connection
        .query_row(
            "SELECT count(*) FROM (SELECT 1 FROM main.schema_migration LIMIT ?1)",
            [read_limit],
            |row| row.get(0),
        )
        .map_err(|_| StorageError::InvalidSchema)?;
    if stored_count != version {
        return Err(StorageError::InvalidSchema);
    }
    for (index, expected) in migrations.iter().take(expected_count).enumerate() {
        let matched: i64 = connection
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM main.schema_migration
                    WHERE version = ?1
                      AND typeof(version) = 'integer'
                      AND typeof(name) = 'text'
                      AND typeof(sql) = 'text'
                      AND name = ?2 COLLATE BINARY
                      AND sql = ?3 COLLATE BINARY
                )",
                rusqlite::params![(index + 1) as i64, expected.name, expected.sql],
                |row| row.get(0),
            )
            .map_err(|_| StorageError::InvalidSchema)?;
        if matched != 1 {
            return Err(StorageError::InvalidSchema);
        }
    }
    Ok(expected_count)
}

fn validate_ledger_object(connection: &Connection) -> Result<()> {
    let ledger: Option<(String, Option<String>)> = connection
        .query_row(
            "SELECT type, sql FROM main.sqlite_schema WHERE name = 'schema_migration'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| StorageError::InvalidSchema)?;
    let Some((object_type, Some(sql))) = ledger else {
        return Err(StorageError::InvalidSchema);
    };
    let prefix = b"CREATE TABLE";
    let trimmed = sql.trim_start();
    if object_type != "table"
        || trimmed.len() < prefix.len()
        || !trimmed.as_bytes()[..prefix.len()].eq_ignore_ascii_case(prefix)
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

pub(crate) fn validate_integrity(connection: &Connection) -> Result<()> {
    let mut check = connection.prepare("PRAGMA integrity_check")?;
    let checks = check
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let foreign_key_violation = connection
        .prepare("PRAGMA foreign_key_check")?
        .query([])?
        .next()?
        .is_some();
    if checks != ["ok"] || foreign_key_violation {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

pub(crate) fn apply(connection: &mut Connection, migrations: &[Migration]) -> Result<()> {
    apply_observed(connection, migrations, || {})
}

pub(crate) fn apply_observed(
    connection: &mut Connection,
    migrations: &[Migration],
    before_commit: impl FnOnce(),
) -> Result<()> {
    // Table rebuilds (for example migration 013) follow the SQLite procedure:
    // foreign-key enforcement must be off before BEGIN, because the pragma is
    // a no-op inside a transaction. Disabling it for the migration transaction
    // is safe because apply_in_transaction validates integrity (including a
    // foreign-key check) before COMMIT, and enforcement is restored after.
    // Migrations therefore must not rely on FK actions (CASCADE/RESTRICT)
    // firing mid-migration; none of the shipped migrations do.
    connection.pragma_update(None, "foreign_keys", false)?;
    let result = apply_in_transaction(connection, migrations, before_commit);
    let restore = connection.pragma_update(None, "foreign_keys", true);
    result?;
    restore?;
    Ok(())
}

fn apply_in_transaction(
    connection: &mut Connection,
    migrations: &[Migration],
    before_commit: impl FnOnce(),
) -> Result<()> {
    // The schema changes, seeds, ledger, and version are one commit, including
    // when several future migrations are pending. Drop rolls back on any error.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = version(&transaction, migrations)?;
    if current == 0 {
        transaction.execute_batch(LEDGER_TABLE_SQL)?;
        transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
    }
    for (index, migration) in migrations.iter().enumerate().skip(current) {
        transaction.execute_batch(migration.sql)?;
        transaction.execute(
            "INSERT INTO schema_migration (version, name, sql) VALUES (?1, ?2, ?3)",
            rusqlite::params![(index + 1) as i64, migration.name, migration.sql],
        )?;
    }
    transaction.pragma_update(None, "user_version", migrations.len() as i64)?;
    validate_integrity(&transaction)?;
    crate::read_startup_view(&transaction)?;
    before_commit();
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEDGER_SQL: &str = "CREATE TABLE placeholder (id INTEGER);";

    fn migration() -> [Migration; 1] {
        [Migration {
            name: "001_initial",
            sql: LEDGER_SQL,
        }]
    }

    #[test]
    fn version_rejects_a_view_spoofing_the_ledger() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        connection
            .pragma_update(None, "user_version", 1_i64)
            .unwrap();
        connection
            .execute_batch(
                "CREATE VIEW schema_migration (version, name, sql) AS
                 SELECT 1, '001_initial', 'CREATE TABLE placeholder (id INTEGER);';",
            )
            .unwrap();

        assert_eq!(
            version(&connection, &migration()),
            Err(StorageError::InvalidSchema)
        );
    }

    #[test]
    fn version_rejects_malformed_ledger_row_types_as_invalid_schema() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        connection
            .pragma_update(None, "user_version", 1_i64)
            .unwrap();
        connection
            .execute_batch(
                "CREATE TABLE schema_migration (version TEXT, name TEXT, sql TEXT);
                 INSERT INTO schema_migration
                 VALUES ('1', '001_initial', 'CREATE TABLE placeholder (id INTEGER);');",
            )
            .unwrap();

        assert_eq!(
            version(&connection, &migration()),
            Err(StorageError::InvalidSchema)
        );
    }

    #[test]
    fn version_accepts_a_valid_ledger_and_rejects_extra_rows() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        connection
            .pragma_update(None, "user_version", 1_i64)
            .unwrap();
        connection.execute_batch(LEDGER_TABLE_SQL).unwrap();
        connection
            .execute(
                "INSERT INTO schema_migration (version, name, sql) VALUES (1, ?1, ?2)",
                rusqlite::params!["001_initial", LEDGER_SQL],
            )
            .unwrap();

        assert_eq!(version(&connection, &migration()), Ok(1));

        connection
            .execute(
                "INSERT INTO schema_migration (version, name, sql) VALUES (2, '002_extra', ?1)",
                [LEDGER_SQL],
            )
            .unwrap();
        assert_eq!(
            version(&connection, &migration()),
            Err(StorageError::InvalidSchema)
        );
    }
}
