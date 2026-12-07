//! The one app database: one SQLite file, one connection, one migration chain.
//!
//! ```text
//!   settings (and later features) ── run(|tx| ...) ──► queue ──► "vrc-db" thread ──► SQLite
//! ```
//!
//! Features own their SQL and go through [`Database::run`]; hosts never see SQL.
//! Session credentials don't belong here: they use `SecureStore`.

use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use rusqlite::{Connection, Transaction, TransactionBehavior};
use tokio::sync::oneshot;

/// Entry `n` upgrades the schema from version `n` to `n + 1` (`PRAGMA user_version`).
/// Append only: a released entry must never change.
const MIGRATIONS: &[&str] = &["CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);"];

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("the app database is unavailable")]
    Unavailable,
    #[error("the app database uses unsupported schema version {0}")]
    UnsupportedSchema(usize),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

type Job = Box<dyn FnOnce(Result<&mut Connection, DatabaseError>) + Send>;

pub struct Database(mpsc::Sender<Job>);

impl Database {
    /// Hosts give it a private file path. The file is opened by the first job; if that
    /// fails, the job gets the error and the next one tries again.
    pub fn start(path: impl Fn() -> Option<PathBuf> + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        let spawned = std::thread::Builder::new().name("vrc-db".into()).spawn(move || {
            let mut db = None;
            for job in rx {
                // A panicking job drops its transaction (rollback) and its reply; the
                // jobs after it still run.
                let finished = catch_unwind(AssertUnwindSafe(|| job(connect(&mut db, &path))));
                if finished.is_err() {
                    tracing::error!("a database job panicked");
                }
            }
        });
        // Without the thread the queue is closed, so every job reports Unavailable.
        if let Err(error) = spawned {
            tracing::error!("couldn't start the database thread: {error}");
        }
        Self(tx)
    }

    /// Runs `job` in one transaction: committed if it returns `Ok`, rolled back if not.
    /// Queued by this call, not by polling the future, so jobs run in call order.
    pub(crate) fn run<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Transaction) -> rusqlite::Result<T> + Send + 'static,
    ) -> impl Future<Output = Result<T, DatabaseError>> + Send + 'static {
        let (reply, result) = oneshot::channel();
        // A failed send drops `reply`, which the future below reports as Unavailable.
        let _ = self.0.send(Box::new(move |db| {
            let _ = reply.send(db.and_then(|db| Ok(transact(db, job)?)));
        }));
        async move { result.await.map_err(|_| DatabaseError::Unavailable)? }
    }
}

fn connect<'a>(
    db: &'a mut Option<Connection>,
    path: &impl Fn() -> Option<PathBuf>,
) -> Result<&'a mut Connection, DatabaseError> {
    match db {
        Some(db) => Ok(db),
        empty => Ok(empty.insert(open(path().ok_or(DatabaseError::Unavailable)?, MIGRATIONS)?)),
    }
}

fn transact<T>(db: &mut Connection, job: impl FnOnce(&Transaction) -> rusqlite::Result<T>) -> rusqlite::Result<T> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let value = job(&tx)?;
    tx.commit()?;
    Ok(value)
}

fn open(path: PathBuf, migrations: &[&str]) -> Result<Connection, DatabaseError> {
    let mut db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    // Checked first, so a file from a newer app isn't touched.
    let version = schema_version(&db)?;
    if version > migrations.len() {
        return Err(DatabaseError::UnsupportedSchema(version));
    }
    // SQLite ignores these inside a transaction, so they come before the migrations.
    db.pragma_update(None, "journal_mode", "WAL")?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    db.pragma_update(None, "foreign_keys", true)?;
    // One transaction per version, so a crash or error leaves a complete older schema.
    for (version, sql) in migrations.iter().enumerate().skip(version) {
        transact(&mut db, |tx| {
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", version + 1)
        })?;
    }
    Ok(db)
}

fn schema_version(db: &Connection) -> rusqlite::Result<usize> {
    db.pragma_query_value(None, "user_version", |row| row.get(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    const V1: &str = "CREATE TABLE a (x INTEGER);";
    const V2: &str = "INSERT INTO a VALUES (2); CREATE TABLE b (y INTEGER);";

    fn temp_file() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.sqlite3");
        (dir, path)
    }

    fn rows(db: &Connection) -> i64 {
        db.query_row("SELECT count(*) FROM a", [], |r| r.get(0)).unwrap()
    }

    #[test]
    fn fresh_and_older_files_reach_the_newest_version_once() {
        let (_dir, path) = temp_file();
        let fresh = open(":memory:".into(), &[V1, V2]).unwrap();
        assert_eq!((schema_version(&fresh).unwrap(), rows(&fresh)), (2, 1));

        let old = open(path.clone(), &[V1]).unwrap();
        old.execute("INSERT INTO a VALUES (1)", []).unwrap();
        drop(old);
        for _ in 0..2 {
            let db = open(path.clone(), &[V1, V2]).unwrap();
            assert_eq!((schema_version(&db).unwrap(), rows(&db)), (2, 2), "kept the old row, ran V2 once");
        }
    }

    #[test]
    fn a_failed_migration_leaves_the_older_version_intact() {
        let (_dir, path) = temp_file();
        drop(open(path.clone(), &[V1]).unwrap());

        let half_broken = "INSERT INTO a VALUES (9); CREATE TABLE a (x INTEGER);";
        assert!(open(path.clone(), &[V1, half_broken]).is_err());

        let db = open(path, &[V1]).unwrap();
        assert_eq!((schema_version(&db).unwrap(), rows(&db)), (1, 0));
    }

    #[test]
    fn a_newer_schema_is_refused_and_left_untouched() {
        let (_dir, path) = temp_file();
        let newer = Connection::open(&path).unwrap();
        newer.pragma_update(None, "user_version", 7).unwrap();
        drop(newer);
        let before = std::fs::read(&path).unwrap();

        assert!(matches!(open(path.clone(), &[V1]), Err(DatabaseError::UnsupportedSchema(7))));
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }

    #[test]
    fn connections_use_wal_and_enforce_foreign_keys() {
        let (_dir, path) = temp_file();
        let db = open(path, &[V1]).unwrap();
        let journal: String = db.pragma_query_value(None, "journal_mode", |r| r.get(0)).unwrap();
        let foreign_keys: bool = db.pragma_query_value(None, "foreign_keys", |r| r.get(0)).unwrap();
        assert_eq!((journal.as_str(), foreign_keys), ("wal", true));
    }

    #[tokio::test]
    async fn a_failing_or_panicking_job_rolls_back_and_the_next_one_runs() {
        let db = Database::start(|| Some(":memory:".into()));
        let insert = |tx: &Transaction| tx.execute("INSERT INTO settings VALUES ('k', 'v')", []);

        let failed = db.run(move |tx| {
            insert(tx)?;
            tx.execute("not sql", [])
        });
        assert!(matches!(failed.await, Err(DatabaseError::Sqlite(_))));

        let panicked = db.run(move |tx| -> rusqlite::Result<()> {
            insert(tx)?;
            panic!("expected by this test");
        });
        assert!(matches!(panicked.await, Err(DatabaseError::Unavailable)));

        let left: i64 = db.run(|tx| tx.query_row("SELECT count(*) FROM settings", [], |r| r.get(0))).await.unwrap();
        assert_eq!(left, 0);
    }

    #[tokio::test]
    async fn a_failed_open_is_retried_by_the_next_job() {
        let ready = Arc::new(AtomicBool::new(false));
        let db = Database::start({
            let ready = ready.clone();
            move || ready.load(Ordering::SeqCst).then(|| ":memory:".into())
        });
        assert!(matches!(db.run(|_| Ok(())).await, Err(DatabaseError::Unavailable)));
        ready.store(true, Ordering::SeqCst);
        db.run(|_| Ok(())).await.unwrap();
    }
}
