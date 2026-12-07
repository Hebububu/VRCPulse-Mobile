//! Device preferences, stored in the app database.

use std::future::Future;

use rusqlite::{params, OptionalExtension};

use crate::database::{Database, DatabaseError};

#[derive(Debug, Clone, Copy)]
pub enum Preference {
    Language,
    Theme,
}

impl Preference {
    fn key(self) -> &'static str {
        match self {
            Self::Language => "language",
            Self::Theme => "theme",
        }
    }
}

/// The saved value. `legacy` is saved first if there is none yet.
pub fn load(
    db: &Database,
    pref: Preference,
    legacy: Option<String>,
) -> impl Future<Output = Result<Option<String>, DatabaseError>> + Send + 'static {
    db.run(move |tx| {
        if let Some(legacy) = legacy {
            tx.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO NOTHING",
                params![pref.key(), legacy],
            )?;
        }
        tx.query_row("SELECT value FROM settings WHERE key = ?1", [pref.key()], |row| row.get(0)).optional()
    })
}

/// Enqueues immediately so consecutive UI selections save in selection order.
pub fn save(
    db: &Database,
    pref: Preference,
    value: &'static str,
) -> impl Future<Output = Result<(), DatabaseError>> + Send + 'static {
    db.run(move |tx| {
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![pref.key(), value],
        )?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn native_choice_wins_over_legacy_and_queued_writes_keep_their_order() {
        let db = Database::start(|| Some(":memory:".into()));
        assert_eq!(load(&db, Preference::Language, Some("ko".into())).await.unwrap().as_deref(), Some("ko"));

        let first = save(&db, Preference::Language, "en");
        let last = save(&db, Preference::Language, "ja");
        last.await.unwrap();
        first.await.unwrap();
        assert_eq!(load(&db, Preference::Language, Some("ko".into())).await.unwrap().as_deref(), Some("ja"));
        assert_eq!(load(&db, Preference::Theme, None).await.unwrap(), None);
    }

    /// The file as written by builds from before the shared database.
    #[tokio::test]
    async fn an_existing_settings_file_keeps_its_choices() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.sqlite3");
        let old = rusqlite::Connection::open(&path).unwrap();
        old.execute_batch(
            "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO settings VALUES ('language', 'ja'), ('theme', 'dark');
             PRAGMA user_version = 1;",
        )
        .unwrap();
        drop(old);

        for _ in 0..2 {
            let path = path.clone();
            let db = Database::start(move || Some(path.clone()));
            assert_eq!(load(&db, Preference::Language, Some("ko".into())).await.unwrap().as_deref(), Some("ja"));
            assert_eq!(load(&db, Preference::Theme, None).await.unwrap().as_deref(), Some("dark"));
        }
    }
}
