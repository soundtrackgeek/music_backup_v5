//! Consistent copies of the live catalog, shared by every backup path.
//!
//! The catalog runs in WAL mode, so recent commits may exist only in the `-wal` file. A copy
//! of the main file alone is complete only after a full checkpoint, and SQLite reports an
//! unfinished checkpoint in its result row rather than as an error.
use anyhow::{anyhow, bail, Context, Result};
use rusqlite::Connection;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static STAGING_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// How long the pre-backup checkpoint may wait for readers of older snapshots.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CheckpointRetry {
    /// SQLite busy wait for one FULL checkpoint attempt (it blocks new writers meanwhile).
    pub(crate) attempt_wait: Duration,
    /// Pause between attempts, with the writer lock released.
    pub(crate) pause: Duration,
    /// Total time to keep trying before copying the backup through SQLite instead.
    pub(crate) budget: Duration,
}

impl CheckpointRetry {
    #[cfg(not(test))]
    pub(crate) const DEFAULT: Self = Self {
        attempt_wait: Duration::from_secs(5),
        pause: Duration::from_millis(500),
        budget: Duration::from_secs(30),
    };
    #[cfg(test)]
    pub(crate) const DEFAULT: Self = Self {
        attempt_wait: Duration::from_millis(50),
        pause: Duration::from_millis(20),
        budget: Duration::from_millis(300),
    };
}

/// How the recovery backup reads a consistent catalog image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackupCopy {
    /// Every committed WAL frame is in the main file, so a fast platform file copy is complete.
    FileCopy,
    /// Another connection pinned an older snapshot, so the checkpoint could not finish. Copy
    /// the latest committed state (main file plus WAL) through SQLite's online backup API.
    SqliteSnapshot,
}

fn data_version(conn: &Connection) -> Result<i64> {
    conn.query_row("PRAGMA data_version", [], |row| row.get(0))
        .context("Could not identify concurrent catalog changes")
}

/// Moves every committed WAL frame into the main catalog file so the recovery backup can be a
/// plain file copy, and returns the data version the backup will cover.
///
/// A FULL checkpoint cannot finish while another connection (typically Aurora reading the
/// catalog) still holds a snapshot older than the latest commit. Retry in short attempts,
/// releasing the writer lock between them. If the reader outlasts the budget, the backup is
/// taken through SQLite instead, which old readers cannot block.
pub(crate) fn checkpoint_for_backup(
    conn: &Connection,
    retry: CheckpointRetry,
    progress: &mut impl FnMut(&str, &str),
) -> Result<(i64, BackupCopy)> {
    let original_wait: i64 = conn.query_row("PRAGMA busy_timeout", [], |row| row.get(0))?;
    conn.busy_timeout(retry.attempt_wait)?;
    let started = Instant::now();
    let result = (|| -> Result<(i64, BackupCopy)> {
        for attempt in 1.. {
            let version = data_version(conn)?;
            let (busy, frames, checkpointed): (i64, i64, i64) =
                conn.query_row("PRAGMA wal_checkpoint(FULL)", [], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })?;
            if busy == 0 && frames == checkpointed {
                return Ok((version, BackupCopy::FileCopy));
            }
            if started.elapsed() + retry.pause >= retry.budget {
                break;
            }
            progress(
                "backingUp",
                &format!(
                    "Waiting for another app to finish reading the catalog before the recovery backup (attempt {}).",
                    attempt + 1
                ),
            );
            std::thread::sleep(retry.pause);
        }
        progress(
            "backingUp",
            "Another app is still reading the catalog; copying the recovery backup through SQLite instead.",
        );
        Ok((data_version(conn)?, BackupCopy::SqliteSnapshot))
    })();
    conn.busy_timeout(Duration::from_millis(original_wait.max(0) as u64))?;
    result
}

/// Backs up the catalog to the new file `destination`, including every committed change.
///
/// The calling thread must not have a write transaction open: this holds the catalog's write
/// lock while it copies, so no other app can commit partway through.
pub(crate) fn backup_catalog(
    db_path: &Path,
    destination: &Path,
    progress: &mut impl FnMut(&str, &str),
) -> Result<()> {
    let conn = Connection::open(db_path)
        .with_context(|| format!("Could not open active database {}", db_path.display()))?;
    conn.busy_timeout(Duration::from_secs(15))?;
    let (version, copy) = checkpoint_for_backup(&conn, CheckpointRetry::DEFAULT, progress)
        .context("Could not checkpoint SQLite WAL before the database backup")?;
    conn.execute_batch("BEGIN IMMEDIATE")
        .context("Could not lock the catalog for its backup")?;
    // A commit between the checkpoint and the lock may be only in the WAL.
    let copy = if data_version(&conn)? == version {
        copy
    } else {
        BackupCopy::SqliteSnapshot
    };
    write_backup(db_path, destination, copy)?;
    conn.execute_batch("ROLLBACK")?;
    Ok(())
}

/// Copies the catalog to `destination`, which appears only once the copy is complete.
/// The caller holds the catalog's write lock.
pub(crate) fn write_backup(db_path: &Path, destination: &Path, copy: BackupCopy) -> Result<()> {
    // Not a `.sqlite3` name, so an unfinished copy is never listed as a backup.
    let temporary = destination.with_extension("sqlite3.partial");
    drop(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
            .with_context(|| format!("Could not create backup file {}", temporary.display()))?,
    );
    let result = (|| -> Result<()> {
        match copy {
            // Use the platform's file-copy implementation (CopyFileEx on Windows), rather
            // than hundreds of thousands of small userspace reads and writes for large catalogs.
            BackupCopy::FileCopy => {
                fs::copy(db_path, &temporary)?;
            }
            BackupCopy::SqliteSnapshot => copy_catalog_through_sqlite(db_path, &temporary)?,
        }
        fs::OpenOptions::new()
            .write(true)
            .open(&temporary)?
            .sync_all()?;
        fs::rename(&temporary, destination)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result.with_context(|| {
        format!(
            "Could not back up the database from {} to {}",
            db_path.display(),
            destination.display()
        )
    })
}

/// Copies the latest committed catalog, including WAL frames not yet checkpointed, through
/// SQLite's online backup API. The caller holds the catalog's write lock, so the image cannot
/// change while it is copied, and a reader pinned on an older snapshot does not block it.
///
/// SQLite writes the copy page by page, which is very slow inside a cloud-synced folder such
/// as OneDrive (about 0.6 MB/s, hours for a large catalog). The copy is therefore built next
/// to the catalog on local storage and then moved to `destination` with one platform file
/// copy, the same fast path an ordinary backup uses.
fn copy_catalog_through_sqlite(db_path: &Path, destination: &Path) -> Result<()> {
    let directory = db_path
        .parent()
        .ok_or_else(|| anyhow!("The catalog path has no directory"))?;
    let staging = directory.join(format!(
        "catalog-backup-staging-{:08x}-{:016x}.sqlite3",
        std::process::id(),
        STAGING_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| -> Result<()> {
        snapshot_catalog(db_path, &staging)?;
        fs::copy(&staging, destination)
            .context("Could not copy the staged recovery backup to the backup folder")?;
        Ok(())
    })();
    let _ = fs::remove_file(&staging);
    result
}

fn snapshot_catalog(db_path: &Path, staging: &Path) -> Result<()> {
    let source = Connection::open_with_flags(db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    source.busy_timeout(Duration::from_secs(15))?;
    let mut target = Connection::open(staging)?;
    target.execute_batch("PRAGMA journal_mode=OFF; PRAGMA synchronous=OFF;")?;
    {
        let backup = rusqlite::backup::Backup::new(&source, &mut target)?;
        // One step copies every page inside a single read transaction.
        match backup.step(-1)? {
            rusqlite::backup::StepResult::Done => {}
            other => bail!("SQLite could not finish the catalog backup ({other:?})"),
        }
    }
    target.close().map_err(|(_, error)| error)?;
    source.close().map_err(|(_, error)| error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(path: &Path) -> i64 {
        Connection::open(path)
            .unwrap()
            .query_row("SELECT COUNT(*) FROM t", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn backup_includes_commits_an_old_reader_keeps_in_the_wal() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("music-library.sqlite3");
        let writer = Connection::open(&db).unwrap();
        writer
            .execute_batch(
                "PRAGMA journal_mode=WAL; CREATE TABLE t(x); INSERT INTO t VALUES(1);
                 PRAGMA wal_checkpoint(TRUNCATE);",
            )
            .unwrap();
        let reader = Connection::open(&db).unwrap();
        reader.execute_batch("BEGIN; SELECT * FROM t;").unwrap();
        writer.execute_batch("INSERT INTO t VALUES(2);").unwrap();

        let pinned = dir.path().join("pinned.sqlite3");
        backup_catalog(&db, &pinned, &mut |_, _| {}).unwrap();
        assert_eq!(rows(&pinned), 2);

        // Without the reader the ordinary file copy is complete too.
        reader.execute_batch("COMMIT").unwrap();
        let plain = dir.path().join("plain.sqlite3");
        backup_catalog(&db, &plain, &mut |_, _| {}).unwrap();
        assert_eq!(rows(&plain), 2);

        // The write lock is released, and no partial or staging copy is left.
        writer.execute_batch("INSERT INTO t VALUES(3);").unwrap();
        for entry in fs::read_dir(dir.path()).unwrap() {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            assert!(!name.contains("partial") && !name.contains("staging"), "{name}");
        }
    }
}
