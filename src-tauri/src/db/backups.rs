use super::{
    configure, count_rows, migrate, BackupMetadata, LATEST_SCHEMA_VERSION, MIGRATION_LOCK,
};
#[cfg(not(test))]
use super::{database_path, open_read};
use crate::models::{DatabaseBackup, DatabaseRestoreSummary};
use anyhow::{anyhow, bail, Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OpenFlags};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(test))]
use tauri::AppHandle;

#[cfg(not(test))]
pub fn list_database_backups_for_app(app: &AppHandle) -> Result<Vec<DatabaseBackup>> {
    let (conn, db_path) = open_read(app)?;
    list_database_backups(&conn, &db_path)
}

#[cfg(not(test))]
pub fn restore_database_backup_for_app(
    app: &AppHandle,
    backup_path: String,
) -> Result<DatabaseRestoreSummary> {
    let db_path = database_path(app)?;
    restore_database_backup(&db_path, &backup_path)
}

pub fn list_database_backups(conn: &Connection, db_path: &Path) -> Result<Vec<DatabaseBackup>> {
    let metadata_by_path = database_backup_metadata(conn)?;
    let backup_dir = backup_directory_for_db_path(db_path)?;
    if !backup_dir.exists() {
        return Ok(Vec::new());
    }

    let mut backups = fs::read_dir(&backup_dir)
        .with_context(|| format!("Could not read backup directory {}", backup_dir.display()))?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            entry.file_type().is_ok_and(|file_type| file_type.is_file())
                && is_database_backup_file(&entry.path())
        })
        .map(|entry| {
            let path = entry.path();
            let key = backup_path_key(&path);
            let metadata = metadata_by_path.get(&key);
            database_backup_from_file(&path, metadata)
        })
        .collect::<Result<Vec<_>>>()?;

    backups.sort_by(|left, right| right.created_at.cmp(&left.created_at));
    Ok(backups)
}

pub fn restore_database_backup(
    db_path: &Path,
    backup_path: &str,
) -> Result<DatabaseRestoreSummary> {
    super::pool_for_path(db_path)?
        .with_replacement(|| restore_database_backup_exclusive(db_path, backup_path))
}

fn restore_database_backup_exclusive(
    db_path: &Path,
    backup_path: &str,
) -> Result<DatabaseRestoreSummary> {
    let source_path = resolve_database_backup_path(db_path, backup_path)?;
    let source_schema = read_database_schema_version(&source_path).with_context(|| {
        format!(
            "Could not read backup schema version from {}",
            source_path.display()
        )
    })?;

    if !schema_version_can_restore(source_schema) {
        bail!("Backup schema version {source_schema} cannot be restored by this app version");
    }

    let metadata_by_path = if db_path.exists() {
        match Connection::open(db_path) {
            Ok(conn) => database_backup_metadata(&conn).unwrap_or_default(),
            Err(_) => HashMap::new(),
        }
    } else {
        HashMap::new()
    };
    let source_key = backup_path_key(&source_path);
    let restored_backup =
        database_backup_from_file(&source_path, metadata_by_path.get(&source_key))?;

    let pre_restore_backup_path = {
        let _restore_guard = MIGRATION_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let pre_restore_backup_path = create_database_file_backup(db_path, "restore")?;

        if let Some(parent) = db_path.parent() {
            fs::create_dir_all(parent).with_context(|| {
                format!("Could not create database directory {}", parent.display())
            })?;
        }

        replace_catalog(&source_path, db_path)?;

        pre_restore_backup_path
    };

    let conn = Connection::open(db_path)
        .with_context(|| format!("Could not open restored database at {}", db_path.display()))?;
    configure(&conn)?;
    migrate(&conn)?;

    if let Some(pre_restore_backup_path) = &pre_restore_backup_path {
        let source_size_bytes = fs::metadata(&source_path)
            .map(|metadata| metadata.len() as i64)
            .unwrap_or_default();
        conn.execute(
            "
            INSERT INTO database_backups (
                created_at, operation, source_path, source_size_bytes, backup_path
            ) VALUES (?1, 'restore', ?2, ?3, ?4)
            ",
            params![
                Utc::now().to_rfc3339(),
                source_path.display().to_string(),
                source_size_bytes,
                pre_restore_backup_path.display().to_string()
            ],
        )
        .context("Could not record pre-restore backup metadata")?;
    }

    let schema_version = conn
        .query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
        .context("Could not read restored database schema version")?;
    let track_count = count_rows(&conn, "tracks")?;
    let album_count = count_rows(&conn, "albums")?;

    Ok(DatabaseRestoreSummary {
        restored_backup,
        pre_restore_backup_path: pre_restore_backup_path
            .as_ref()
            .map(|path| path.display().to_string()),
        track_count,
        album_count,
        schema_version,
    })
}

/// Swaps `source` in as the live catalog. The new file is copied in full beside the catalog
/// first, so a crash, a full disk or a lock leaves the current catalog as it was. The copy must
/// also pass SQLite's own check, because a damaged file can still have a readable header.
fn replace_catalog(source: &Path, db_path: &Path) -> Result<()> {
    let mut staging = db_path.as_os_str().to_os_string();
    staging.push(".restoring");
    let staging = PathBuf::from(staging);
    let result = (|| -> Result<()> {
        // A WAL left by an interrupted check must never be read as part of this copy.
        remove_sqlite_sidecars(&staging)?;
        let copied = fs::copy(source, &staging).with_context(|| {
            format!("Could not copy backup {} for the restore", source.display())
        })?;
        let expected = fs::metadata(source)?.len();
        if copied != expected {
            bail!("The backup copy is incomplete ({copied} of {expected} bytes)");
        }
        fs::OpenOptions::new()
            .write(true)
            .open(&staging)?
            .sync_all()?;
        verify_catalog_copy(&staging).with_context(|| {
            format!(
                "Backup {} is damaged or could not be checked. The current catalog was not changed",
                source.display()
            )
        })?;
        remove_sqlite_sidecars(&staging)?;
        if db_path.exists() {
            // Empties the WAL before its file is removed, and fails while another app reads it.
            super::checkpoint_truncate_path(db_path).context(
                "Another app is using the catalog. Close Aurora and try the restore again",
            )?;
        }
        remove_sqlite_sidecars(db_path)
            .context("Another app has the catalog open. Close Aurora and try the restore again")?;
        fs::rename(&staging, db_path).with_context(|| {
            format!(
                "Could not restore backup {} to {}. The current catalog was not changed",
                source.display(),
                db_path.display()
            )
        })
    })();
    if result.is_err() {
        let _ = remove_sqlite_sidecars(&staging);
        let _ = fs::remove_file(&staging);
    }
    result
}

/// Fails unless SQLite's `quick_check` finds the database at `path` intact.
fn verify_catalog_copy(path: &Path) -> Result<()> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    // Catalog indexes use `unicode_lower`, which SQLite needs to read the schema's expressions.
    super::configure_reader(&conn)?;
    let report: String = conn.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if report != "ok" {
        bail!("SQLite quick_check reported: {report}");
    }
    Ok(())
}

/// Folder created inside the user's OneDrive so new backups are synced off this machine.
const ONEDRIVE_BACKUP_FOLDER: &str = "_musicbackup";

/// The folder next to the database that held every backup before backups moved to OneDrive.
fn legacy_backup_directory(db_path: &Path) -> Result<PathBuf> {
    Ok(db_path
        .parent()
        .ok_or_else(|| anyhow!("Database path has no parent directory"))?
        .join("backups"))
}

/// First existing OneDrive root among `roots`, with the backup folder appended.
fn onedrive_backup_directory_in(roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .find(|root| root.is_dir())
        .map(|root| root.join(ONEDRIVE_BACKUP_FOLDER))
}

#[cfg(not(test))]
fn onedrive_backup_directory() -> Option<PathBuf> {
    let mut roots = Vec::new();
    for variable in ["OneDrive", "OneDriveConsumer"] {
        if let Some(value) = std::env::var_os(variable).filter(|value| !value.is_empty()) {
            roots.push(PathBuf::from(value));
        }
    }
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        roots.push(PathBuf::from(profile).join("OneDrive"));
    }
    onedrive_backup_directory_in(&roots)
}

// Tests keep backups beside the temporary database and never touch the real OneDrive.
#[cfg(test)]
fn onedrive_backup_directory() -> Option<PathBuf> {
    None
}

/// Where database backups are stored: `<OneDrive>\_musicbackup`, or the local
/// `backups` folder beside the database only when OneDrive is not available.
pub(crate) fn backup_directory_for_db_path(db_path: &Path) -> Result<PathBuf> {
    match onedrive_backup_directory() {
        Some(directory) => Ok(directory),
        None => legacy_backup_directory(db_path),
    }
}

fn database_backup_metadata(conn: &Connection) -> Result<HashMap<String, BackupMetadata>> {
    let mut stmt = conn
        .prepare(
            "
            SELECT b.id, b.created_at, b.operation, b.source_path,
                   b.source_size_bytes, b.backup_path, i.track_rows, i.album_count
            FROM database_backups b
            LEFT JOIN import_runs i ON i.backup_path = b.backup_path
            ORDER BY b.id DESC
            ",
        )
        .context("Could not prepare database backup metadata query")?;

    let rows = stmt
        .query_map([], |row| {
            Ok(BackupMetadata {
                id: row.get(0)?,
                created_at: row.get(1)?,
                operation: row.get(2)?,
                source_path: row.get(3)?,
                source_size_bytes: row.get(4)?,
                backup_path: row.get(5)?,
                track_rows: row.get(6)?,
                album_count: row.get(7)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()
        .context("Could not read database backup metadata")?;

    let mut metadata_by_path = HashMap::new();
    for metadata in rows {
        metadata_by_path.insert(
            backup_path_key(Path::new(&metadata.backup_path)),
            metadata.clone(),
        );
        if let Ok(canonical) = PathBuf::from(&metadata.backup_path).canonicalize() {
            metadata_by_path.insert(backup_path_key(&canonical), metadata);
        }
    }

    Ok(metadata_by_path)
}

fn database_backup_from_file(
    path: &Path,
    metadata: Option<&BackupMetadata>,
) -> Result<DatabaseBackup> {
    let file_metadata = fs::metadata(path)
        .with_context(|| format!("Could not read backup metadata for {}", path.display()))?;
    let schema_version = read_database_schema_version(path).ok();
    let created_at = metadata
        .map(|metadata| metadata.created_at.clone())
        .or_else(|| {
            file_metadata
                .modified()
                .ok()
                .map(|time| DateTime::<Utc>::from(time).to_rfc3339())
        })
        .unwrap_or_else(|| Utc::now().to_rfc3339());
    let operation = metadata
        .map(|metadata| metadata.operation.clone())
        .unwrap_or_else(|| fallback_backup_operation(path));

    Ok(DatabaseBackup {
        id: metadata.map(|metadata| metadata.id),
        created_at,
        operation,
        source_path: metadata.and_then(|metadata| metadata.source_path.clone()),
        source_size_bytes: metadata
            .map(|metadata| metadata.source_size_bytes)
            .unwrap_or_default(),
        backup_path: path.display().to_string(),
        file_size_bytes: file_metadata.len() as i64,
        track_rows: metadata.and_then(|metadata| metadata.track_rows),
        album_count: metadata.and_then(|metadata| metadata.album_count),
        schema_version,
        exists: true,
        can_restore: schema_version
            .map(schema_version_can_restore)
            .unwrap_or(false),
    })
}

fn fallback_backup_operation(path: &Path) -> String {
    let filename = path
        .file_name()
        .map(|value| value.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if filename.contains("before-restore") {
        "restore".to_string()
    } else if filename.contains("before-import") {
        "import".to_string()
    } else {
        "backup".to_string()
    }
}

const DATABASE_BACKUP_PREFIX: &str = "music-library-";

fn sqlite_file_path(path: &Path) -> bool {
    path.extension()
        .map(|extension| extension.eq_ignore_ascii_case("sqlite3"))
        .unwrap_or(false)
}

pub(crate) fn is_database_backup_file(path: &Path) -> bool {
    if !sqlite_file_path(path) {
        return false;
    }
    let Some(filename) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let lower = filename.to_ascii_lowercase();
    lower.starts_with(DATABASE_BACKUP_PREFIX) && !lower.ends_with(".tmp.sqlite3")
}

pub(crate) fn is_orphaned_database_backup_sidecar(path: &Path) -> bool {
    let Some(filename) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let lower = filename.to_ascii_lowercase();
    if !lower.ends_with(".sqlite3-wal") && !lower.ends_with(".sqlite3-shm") {
        return false;
    }
    let base_name = &filename[..filename.len() - 4];
    if !is_database_backup_file(Path::new(base_name)) {
        return false;
    }
    !path.with_file_name(base_name).exists()
}

fn backup_path_key(path: &Path) -> String {
    path.display().to_string().to_lowercase()
}

fn resolve_database_backup_path(db_path: &Path, backup_path: &str) -> Result<PathBuf> {
    let trimmed = backup_path.trim();
    if trimmed.is_empty() {
        bail!("Choose a database backup before restoring");
    }

    let backup_dir = backup_directory_for_db_path(db_path)?;
    fs::create_dir_all(&backup_dir).with_context(|| {
        format!("Could not create backup directory {}", backup_dir.display())
    })?;
    let backup_dir = backup_dir.canonicalize().with_context(|| {
        format!("Could not resolve backup directory {}", backup_dir.display())
    })?;

    let provided = PathBuf::from(trimmed);
    let candidate = if provided.is_absolute() {
        provided
    } else {
        backup_dir.join(provided)
    };

    if !candidate.exists() {
        bail!("Database backup does not exist: {}", candidate.display());
    }
    if !sqlite_file_path(&candidate) {
        bail!("Database backup must be a .sqlite3 file");
    }

    let candidate = candidate
        .canonicalize()
        .with_context(|| format!("Could not resolve database backup {}", candidate.display()))?;
    if !candidate.starts_with(&backup_dir) {
        bail!("Database backup must be inside the app backup directory");
    }
    if !is_database_backup_file(&candidate) {
        bail!("Selected file is not a Music Library database backup");
    }

    Ok(candidate)
}

fn read_database_schema_version(path: &Path) -> Result<i32> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("Could not open SQLite database {}", path.display()))?;
    conn.query_row("PRAGMA user_version", [], |row| row.get::<_, i32>(0))
        .with_context(|| {
            format!(
                "Could not read SQLite schema version from {}",
                path.display()
            )
        })
}

fn schema_version_can_restore(schema_version: i32) -> bool {
    schema_version > 0 && schema_version <= LATEST_SCHEMA_VERSION
}

pub(super) fn create_database_file_backup(
    db_path: &Path,
    operation: &str,
) -> Result<Option<PathBuf>> {
    if !db_path.exists() {
        return Ok(None);
    }

    let backup_dir = backup_directory_for_db_path(db_path)?;
    fs::create_dir_all(&backup_dir)
        .with_context(|| format!("Could not create backup directory {}", backup_dir.display()))?;
    let backup_path = backup_dir.join(format!(
        "music-library-{}-before-{operation}.sqlite3",
        Utc::now().format("%Y%m%d-%H%M%S-%9f")
    ));

    super::catalog_copy::backup_catalog(db_path, &backup_path, &mut |_, _| {})?;

    Ok(Some(backup_path))
}

pub(crate) fn remove_sqlite_sidecars(db_path: &Path) -> Result<()> {
    for suffix in ["-wal", "-shm"] {
        let sidecar = sqlite_sidecar_path(db_path, suffix);
        if sidecar.exists() {
            fs::remove_file(&sidecar).with_context(|| {
                format!("Could not remove SQLite sidecar {}", sidecar.display())
            })?;
        }
    }
    Ok(())
}

fn sqlite_sidecar_path(db_path: &Path, suffix: &str) -> PathBuf {
    let mut path = db_path.as_os_str().to_os_string();
    path.push(suffix);
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_support::*;
    use crate::db::*;

    #[test]
    fn lists_database_backups_with_metadata_and_schema() {
        let temp_dir = temp_test_dir("backup-list");
        let db_path = temp_dir.join("music-library.sqlite3");
        let conn = seeded_file_database(&db_path, "active", "Active Album");
        let backup_dir = backup_directory_for_db_path(&db_path).expect("backup directory");
        fs::create_dir_all(&backup_dir).expect("create backup directory");
        let backup_path = backup_dir.join("music-library-test-before-import.sqlite3");
        drop(seeded_file_database(&backup_path, "backup", "Backup Album"));
        let backup_path_text = backup_path.display().to_string();

        conn.execute(
            "
            INSERT INTO database_backups (
                created_at, operation, source_path, source_size_bytes, backup_path
            )
            VALUES (
                '2026-07-04T10:00:00Z', 'import', 'library.tsv', 456, ?1
            )
            ",
            params![backup_path_text],
        )
        .expect("insert backup metadata");
        conn.execute(
            "
            INSERT INTO import_runs (
                source_path, source_size_bytes, started_at, completed_at,
                status, track_rows, album_count, duration_ms, backup_path
            )
            VALUES (
                'library.tsv', 456, '2026-07-04T10:00:00Z',
                '2026-07-04T10:00:01Z', 'completed', 42, 7, 1, ?1
            )
            ",
            params![backup_path.display().to_string()],
        )
        .expect("insert import run backup link");

        let backups = list_database_backups(&conn, &db_path).expect("list database backups");

        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].operation, "import");
        assert_eq!(backups[0].track_rows, Some(42));
        assert_eq!(backups[0].album_count, Some(7));
        assert_eq!(backups[0].schema_version, Some(LATEST_SCHEMA_VERSION));
        assert!(backups[0].can_restore);

        drop(conn);
        fs::remove_dir_all(temp_dir).expect("remove temp dir");
    }

    #[test]
    fn rejects_restore_paths_outside_backup_directory() {
        let temp_dir = temp_test_dir("backup-escape");
        let db_path = temp_dir.join("music-library.sqlite3");
        drop(seeded_file_database(&db_path, "active", "Active Album"));
        let outside_path = temp_dir.join("outside.sqlite3");
        drop(seeded_file_database(
            &outside_path,
            "outside",
            "Outside Album",
        ));

        let error = restore_database_backup(&db_path, &outside_path.display().to_string())
            .expect_err("reject outside backup path");

        assert!(error
            .to_string()
            .contains("inside the app backup directory"));

        fs::remove_dir_all(temp_dir).expect("remove temp dir");
    }

    #[test]
    fn restores_database_backup_and_creates_pre_restore_backup() {
        let temp_dir = temp_test_dir("backup-restore");
        let db_path = temp_dir.join("music-library.sqlite3");
        drop(seeded_file_database(&db_path, "active", "Active Album"));
        let backup_dir = backup_directory_for_db_path(&db_path).expect("backup directory");
        fs::create_dir_all(&backup_dir).expect("create backup directory");
        let backup_path = backup_dir.join("music-library-test-before-import.sqlite3");
        drop(seeded_file_database(
            &backup_path,
            "restored",
            "Restored Album",
        ));

        let summary = restore_database_backup(&db_path, &backup_path.display().to_string())
            .expect("restore database backup");

        assert_eq!(summary.track_count, 1);
        assert_eq!(summary.album_count, 1);
        assert_eq!(summary.schema_version, LATEST_SCHEMA_VERSION);
        assert!(summary.restored_backup.can_restore);
        let pre_restore_backup_path = summary
            .pre_restore_backup_path
            .expect("pre-restore backup path");
        assert!(PathBuf::from(&pre_restore_backup_path).exists());

        let restored_conn = Connection::open(&db_path).expect("open restored database");
        let album: String = restored_conn
            .query_row("SELECT album FROM albums", [], |row| row.get(0))
            .expect("read restored album");
        assert_eq!(album, "Restored Album");

        let backups =
            list_database_backups(&restored_conn, &db_path).expect("list backups after restore");
        assert!(backups
            .iter()
            .any(|backup| backup.operation == "restore"
                && backup.backup_path == pre_restore_backup_path));

        drop(restored_conn);
        fs::remove_dir_all(temp_dir).expect("remove temp dir");
    }

    #[test]
    fn restore_blocked_by_another_reader_keeps_the_catalog_and_a_complete_backup() {
        let temp = tempfile::tempdir().expect("temp dir");
        let db_path = temp.path().join("music-library.sqlite3");
        let conn = seeded_file_database(&db_path, "active", "Active Album");
        conn.execute_batch("PRAGMA journal_mode=WAL;").expect("WAL");
        let backup_dir = backup_directory_for_db_path(&db_path).expect("backup directory");
        fs::create_dir_all(&backup_dir).expect("create backup directory");
        let backup_path = backup_dir.join("music-library-test-before-import.sqlite3");
        drop(seeded_file_database(&backup_path, "restored", "Restored Album"));

        // Another app reads an older snapshot while a newer commit sits in the WAL.
        let reader = Connection::open(&db_path).expect("reader");
        reader
            .execute_batch("BEGIN; SELECT * FROM albums;")
            .expect("pin snapshot");
        conn.execute("UPDATE albums SET album='Newest Album'", [])
            .expect("commit to the WAL");
        drop(conn);

        let album = |path: &Path| -> String {
            Connection::open(path)
                .and_then(|conn| conn.query_row("SELECT album FROM albums", [], |row| row.get(0)))
                .expect("read album")
        };
        let error = restore_database_backup(&db_path, &backup_path.display().to_string())
            .expect_err("the catalog is in use");
        assert!(format!("{error:#}").contains("Close Aurora"), "{error:#}");
        assert_eq!(album(&db_path), "Newest Album");
        assert!(!temp.path().join("music-library.sqlite3.restoring").exists());
        let saved = fs::read_dir(&backup_dir)
            .expect("backups")
            .map(|entry| entry.expect("entry").path())
            .find(|path| path.to_string_lossy().ends_with("before-restore.sqlite3"))
            .expect("pre-restore backup");
        assert_eq!(album(&saved), "Newest Album");

        reader.execute_batch("COMMIT").expect("release");
        drop(reader);
        restore_database_backup(&db_path, &backup_path.display().to_string())
            .expect("restore once the catalog is free");
        assert_eq!(album(&db_path), "Restored Album");
    }

    #[test]
    fn restore_of_a_damaged_backup_with_a_readable_header_keeps_the_catalog() {
        use std::io::{Seek, SeekFrom, Write};

        let temp = tempfile::tempdir().expect("temp dir");
        let db_path = temp.path().join("music-library.sqlite3");
        drop(seeded_file_database(&db_path, "active", "Active Album"));
        let backup_dir = backup_directory_for_db_path(&db_path).expect("backup directory");
        fs::create_dir_all(&backup_dir).expect("create backup directory");
        let backup_path = backup_dir.join("music-library-test-before-import.sqlite3");
        let backup = seeded_file_database(&backup_path, "restored", "Restored Album");
        let page_size: u64 = backup
            .query_row("PRAGMA page_size", [], |row| row.get(0))
            .expect("page size");
        let tracks_page: u64 = backup
            .query_row(
                "SELECT rootpage FROM sqlite_master WHERE type='table' AND name='tracks'",
                [],
                |row| row.get(0),
            )
            .expect("tracks root page");
        drop(backup);
        assert!(tracks_page > 1, "the header page must stay intact");

        // Overwrite one table page in place: same file size, same readable header.
        let size = fs::metadata(&backup_path).expect("metadata").len();
        let mut file = fs::OpenOptions::new()
            .write(true)
            .open(&backup_path)
            .expect("open backup");
        file.seek(SeekFrom::Start((tracks_page - 1) * page_size))
            .expect("seek");
        file.write_all(&vec![0xFF; page_size as usize])
            .expect("damage page");
        drop(file);
        assert_eq!(fs::metadata(&backup_path).expect("metadata").len(), size);
        assert_eq!(
            read_database_schema_version(&backup_path).expect("readable header"),
            LATEST_SCHEMA_VERSION
        );

        let error = restore_database_backup(&db_path, &backup_path.display().to_string())
            .expect_err("reject the damaged backup");
        let message = format!("{error:#}");
        assert!(message.contains("quick_check reported"), "{message}");
        assert!(message.contains("was not changed"), "{message}");

        let (album, tracks): (String, i64) = Connection::open(&db_path)
            .and_then(|conn| {
                conn.query_row(
                    "SELECT album, (SELECT COUNT(*) FROM tracks) FROM albums",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
            })
            .expect("read the active catalog");
        assert_eq!((album.as_str(), tracks), ("Active Album", 1));
        for suffix in ["", "-wal", "-shm"] {
            let leftover = format!("music-library.sqlite3.restoring{suffix}");
            assert!(!temp.path().join(&leftover).exists(), "{leftover}");
        }
    }

    #[test]
    fn onedrive_backup_directory_uses_first_existing_root() {
        let temp = tempfile::tempdir().expect("temp dir");
        let missing = temp.path().join("missing");
        let root = temp.path().join("OneDrive");
        fs::create_dir(&root).expect("onedrive root");

        assert_eq!(
            onedrive_backup_directory_in(&[missing.clone(), root.clone()]),
            Some(root.join("_musicbackup"))
        );
        assert_eq!(onedrive_backup_directory_in(&[missing]), None);
        assert_eq!(onedrive_backup_directory_in(&[]), None);
    }

    #[test]
    fn backup_directory_falls_back_to_local_folder_without_onedrive() {
        let db_path = Path::new("C:/data/music-library.sqlite3");
        let directory = backup_directory_for_db_path(db_path).expect("directory");
        assert_eq!(directory, Path::new("C:/data").join("backups"));
    }

    #[test]
    fn lists_only_music_library_backups_and_rejects_restoring_other_sqlite_files() {
        let temp_dir = temp_test_dir("backup-filter");
        let db_path = temp_dir.join("music-library.sqlite3");
        let conn = seeded_file_database(&db_path, "active", "Active Album");
        let backup_dir = backup_directory_for_db_path(&db_path).expect("backup directory");
        fs::create_dir_all(&backup_dir).expect("create backup directory");

        let real_backup = backup_dir.join("music-library-20261201-before-import.sqlite3");
        drop(seeded_file_database(&real_backup, "backup", "Backup Album"));
        let aurora_state = backup_dir.join("aurora-state.sqlite3");
        drop(seeded_file_database(&aurora_state, "aurora", "Aurora State"));
        let overlay = backup_dir.join("musicbrainz-overlay-sync.sqlite3");
        drop(seeded_file_database(&overlay, "overlay", "Overlay"));
        let temp_backup = backup_dir.join("music-library-partial.tmp.sqlite3");
        drop(seeded_file_database(&temp_backup, "tmp", "Temp"));

        let backups = list_database_backups(&conn, &db_path).expect("list database backups");
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].backup_path, real_backup.display().to_string());

        let error = restore_database_backup(&db_path, &aurora_state.display().to_string())
            .expect_err("reject non-backup sqlite file");
        assert!(error
            .to_string()
            .contains("not a Music Library database backup"));

        drop(conn);
        fs::remove_dir_all(temp_dir).expect("remove temp dir");
    }
}
