//! Device-local Phase 7 media-read authority storage (issue #506, A1).
//!
//! Scan-root configuration alone never grants audio-content reads. A root
//! must additionally carry an explicit `scan_root_media_grant` row, created
//! and revoked only through these typed methods. Granting is idempotent and
//! preserves the original grant timestamp; revocation deletes only the
//! grant row. Removing a scan root cascades the grant away (migration 023).
//! No path, locator, filename, token, or audio content is stored here.

use super::{Database, Result, StorageError};
use rusqlite::{OptionalExtension, params};

const MAX_OPAQUE_ID_BYTES: usize = 128;

fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

fn validate_stored_grant(granted_at_ms: i64) -> Result<i64> {
    if granted_at_ms <= 0 {
        return Err(StorageError::InvalidSchema);
    }
    Ok(granted_at_ms)
}

impl Database {
    fn media_grant_root_exists(
        connection: &rusqlite::Connection,
        scan_root_id: &str,
    ) -> Result<()> {
        let exists: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM scan_root WHERE id = ?1)",
            [scan_root_id],
            |row| row.get(0),
        )?;
        if exists {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    /// Record explicit media-read authority for one existing scan root.
    /// Idempotent: an existing grant keeps its original timestamp.
    /// Returns the effective `granted_at_ms`.
    pub fn grant_scan_root_media_read(&mut self, scan_root_id: &str, now_ms: i64) -> Result<i64> {
        if !valid_opaque_id(scan_root_id) || now_ms <= 0 {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::media_grant_root_exists(transaction, scan_root_id)?;
            transaction.execute(
                "INSERT INTO scan_root_media_grant (scan_root_id, granted_at_ms)
                 VALUES (?1, ?2)
                 ON CONFLICT(scan_root_id) DO NOTHING",
                params![scan_root_id, now_ms],
            )?;
            let granted_at_ms: i64 = transaction.query_row(
                "SELECT granted_at_ms FROM scan_root_media_grant WHERE scan_root_id = ?1",
                [scan_root_id],
                |row| row.get(0),
            )?;
            validate_stored_grant(granted_at_ms)
        })
    }

    /// Remove media-read authority for one existing scan root. Idempotent:
    /// revoking a root without a grant succeeds. Never deletes the root,
    /// export rows, associations, or audio.
    pub fn revoke_scan_root_media_read(&mut self, scan_root_id: &str) -> Result<()> {
        if !valid_opaque_id(scan_root_id) {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::media_grant_root_exists(transaction, scan_root_id)?;
            transaction.execute(
                "DELETE FROM scan_root_media_grant WHERE scan_root_id = ?1",
                [scan_root_id],
            )?;
            Ok(())
        })
    }

    /// Effective media-read grant timestamp for a root, if one is recorded.
    pub fn scan_root_media_grant(&self, scan_root_id: &str) -> Result<Option<i64>> {
        if !valid_opaque_id(scan_root_id) {
            return Err(StorageError::Conflict);
        }
        let granted_at_ms = self
            .connection
            .query_row(
                "SELECT granted_at_ms FROM scan_root_media_grant WHERE scan_root_id = ?1",
                [scan_root_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(granted_at_ms) = granted_at_ms else {
            return Ok(None);
        };
        let granted_at_ms = validate_stored_grant(granted_at_ms)?;
        let root_exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM scan_root WHERE id = ?1)",
            [scan_root_id],
            |row| row.get(0),
        )?;
        if !root_exists {
            return Err(StorageError::InvalidSchema);
        }
        Ok(Some(granted_at_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new(prefix: &str) -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-{prefix}-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir(&directory).expect("test directory creates");
            Self(directory)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn database(&self) -> PathBuf {
            self.0.join("storage/fruitboard.db")
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn setup() -> (TestDirectory, Database, String) {
        let directory = TestDirectory::new("media-grant");
        let mut database = Database::open(directory.path()).expect("database opens");
        let root = database
            .add_scan_root("Projects", r"C:\Music\Projects")
            .expect("root inserts");
        (directory, database, root.id)
    }

    #[test]
    fn grant_is_explicit_idempotent_and_revocable_without_touching_the_root() {
        let (_directory, mut database, root_id) = setup();

        // Existing-root upgrade boundary (A1): scanner configuration alone
        // records no grant.
        assert_eq!(
            database
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            None
        );

        assert_eq!(
            database
                .grant_scan_root_media_read(&root_id, 1_700_000_000_000)
                .expect("grant records"),
            1_700_000_000_000
        );
        // Idempotent re-grant preserves the original timestamp.
        assert_eq!(
            database
                .grant_scan_root_media_read(&root_id, 1_800_000_000_000)
                .expect("re-grant is a no-op"),
            1_700_000_000_000
        );
        assert_eq!(
            database
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            Some(1_700_000_000_000)
        );

        database
            .revoke_scan_root_media_read(&root_id)
            .expect("revoke");
        assert_eq!(
            database
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            None
        );
        // Revocation is idempotent and the root itself survives.
        database
            .revoke_scan_root_media_read(&root_id)
            .expect("second revoke is a no-op");
        let roots = database.list_scan_roots().expect("roots list");
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0].id, root_id);
    }

    #[test]
    fn grant_rejects_unknown_roots_and_malformed_inputs() {
        let (_directory, mut database, root_id) = setup();

        assert_eq!(
            database.grant_scan_root_media_read("missing-root", 10),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.revoke_scan_root_media_read("missing-root"),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.grant_scan_root_media_read(&root_id, 0),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.grant_scan_root_media_read(&root_id, -1),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.grant_scan_root_media_read(r"..\evil", 10),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.grant_scan_root_media_read("", 10),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.revoke_scan_root_media_read(""),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.scan_root_media_grant(""),
            Err(StorageError::Conflict)
        );
        // None of the rejected calls recorded a grant.
        assert_eq!(
            database
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            None
        );
    }

    #[test]
    fn removing_a_root_cascades_its_media_grant() {
        let (_directory, mut database, root_id) = setup();

        database
            .grant_scan_root_media_read(&root_id, 42)
            .expect("grant records");
        database.remove_scan_root(&root_id).expect("root removes");

        let count: i64 = database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM scan_root_media_grant WHERE scan_root_id = ?1",
                [&root_id],
                |row| row.get(0),
            )
            .expect("count query");
        assert_eq!(count, 0);
    }

    #[test]
    fn migration_023_rolls_back_on_failure_and_recovers_with_grants() {
        use crate::migrations::MIGRATIONS;

        let directory = TestDirectory::new("media-grant-migration");
        let legacy = &MIGRATIONS[..22];
        let mut database = Database::open_with_migrations(directory.path(), legacy)
            .expect("legacy database opens");
        assert_eq!(database.schema_version().expect("schema version"), 22);
        let root = database
            .add_scan_root("Projects", r"C:\Music\Projects")
            .expect("root inserts");
        let root_id = root.id.clone();
        drop(database);

        // A migration whose SQL fails after the CREATE must roll back the
        // whole 023 step: no table, version still 22, ledger unchanged.
        let failing_sql: &str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_table_rollback_probe VALUES (1);",
                MIGRATIONS[22].sql
            )
            .into_boxed_str(),
        );
        let failing = crate::migrations::Migration {
            name: MIGRATIONS[22].name,
            sql: failing_sql,
        };
        let mut attempted: Vec<crate::migrations::Migration> = legacy.to_vec();
        attempted.push(failing);
        assert!(matches!(
            Database::open_with_migrations(directory.path(), &attempted),
            Err(StorageError::MigrationFailed)
        ));
        {
            let connection =
                rusqlite::Connection::open(directory.database()).expect("raw connection");
            let version: i64 = connection
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .expect("user_version");
            assert_eq!(version, 22);
            let ledger: i64 = connection
                .query_row("SELECT COUNT(*) FROM schema_migration", [], |row| {
                    row.get(0)
                })
                .expect("ledger count");
            assert_eq!(ledger, 22);
            let table: i64 = connection
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master
                     WHERE type = 'table' AND name = 'scan_root_media_grant'",
                    [],
                    |row| row.get(0),
                )
                .expect("table probe");
            assert_eq!(table, 0);
        }

        // Real upgrade: pre-migration backup exists, legacy root survives,
        // and no grant exists until explicitly recorded.
        let mut database = Database::open(directory.path()).expect("upgraded database");
        assert_eq!(
            database.schema_version().expect("schema version"),
            MIGRATIONS.len()
        );
        let backups: Vec<_> = std::fs::read_dir(directory.path().join("storage/backups"))
            .expect("backups directory")
            .collect();
        assert!(!backups.is_empty(), "pre-migration backups are retained");
        assert_eq!(
            database
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            None
        );
        database
            .grant_scan_root_media_read(&root_id, 99)
            .expect("grant records");

        // Backup/recovery preserves the grant.
        let backup = database.create_backup().expect("backup creates");
        drop(database);
        let recovered_directory = TestDirectory::new("media-grant-recovered");
        let recovered =
            Database::recover_to(&backup, recovered_directory.path()).expect("recovery succeeds");
        assert_eq!(
            recovered.schema_version().expect("schema version"),
            MIGRATIONS.len()
        );
        assert_eq!(
            recovered
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            Some(99)
        );
    }

    #[test]
    fn stored_grants_with_non_positive_timestamps_fail_closed() {
        let (_directory, mut database, root_id) = setup();
        database
            .grant_scan_root_media_read(&root_id, 42)
            .expect("grant records");
        for invalid in [0_i64, -1] {
            database
                .connection
                .execute_batch("PRAGMA ignore_check_constraints = ON;")
                .expect("constraint bypass for tamper fixture");
            database
                .connection
                .execute(
                    "UPDATE scan_root_media_grant SET granted_at_ms = ?1 WHERE scan_root_id = ?2",
                    params![invalid, &root_id],
                )
                .expect("stored grant tampered");
            database
                .connection
                .execute_batch("PRAGMA ignore_check_constraints = OFF;")
                .expect("constraint restored");
            assert!(
                matches!(
                    database.scan_root_media_grant(&root_id),
                    Err(StorageError::InvalidSchema)
                ),
                "stored grant {invalid} must fail closed on read"
            );
            assert!(
                matches!(
                    database.grant_scan_root_media_read(&root_id, 100),
                    Err(StorageError::InvalidSchema)
                ),
                "stored grant {invalid} must fail closed on idempotent grant"
            );
        }
        database
            .revoke_scan_root_media_read(&root_id)
            .expect("revocation still removes corrupt authority");
        assert_eq!(
            database
                .scan_root_media_grant(&root_id)
                .expect("grant read"),
            None
        );
    }

    #[test]
    fn orphan_stored_grant_rows_fail_closed() {
        let (_directory, database, _root_id) = setup();
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = OFF;")
            .expect("foreign keys disabled for tamper fixture");
        database
            .connection
            .execute(
                "INSERT INTO scan_root_media_grant (scan_root_id, granted_at_ms)
                 VALUES ('orphan-root', 10)",
                [],
            )
            .expect("orphan grant inserted");
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = ON;")
            .expect("foreign keys restored");
        assert!(matches!(
            database.scan_root_media_grant("orphan-root"),
            Err(StorageError::InvalidSchema)
        ));
    }
}
