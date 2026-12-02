//! Device preferences shared by native hosts. Session credentials use SecureStore.

use std::future::Future;
use std::path::PathBuf;
use std::sync::mpsc;

use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use tokio::sync::oneshot;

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

#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    #[error("settings storage is unavailable")]
    Unavailable,
    #[error("settings storage uses unsupported schema version {0}")]
    UnsupportedSchema(u32),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

type Reply<T> = oneshot::Sender<Result<T, SettingsError>>;

enum Command {
    Load(Preference, Option<String>, Reply<Option<String>>),
    Save(Preference, &'static str, Reply<()>),
}

/// The single owning queue makes writes follow UI submission order and keeps SQLite
/// I/O off the UI and engine's async workers. Hosts give it a private file path.
pub struct SettingsStore(mpsc::Sender<Command>);

impl SettingsStore {
    pub fn start(path: impl Fn() -> Option<PathBuf> + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        crate::global::spawn(async move {
            let _ = tokio::task::spawn_blocking(move || {
                let mut db = None;
                for command in rx {
                    let connection = match &mut db {
                        Some(db) => Ok(db),
                        empty => path().ok_or(SettingsError::Unavailable)
                            .and_then(open)
                            .map(|opened| empty.insert(opened)),
                    };
                    match command {
                        Command::Load(pref, legacy, reply) => {
                            let result = connection.and_then(|db| load(db, pref, legacy.as_deref()));
                            let _ = reply.send(result);
                        }
                        Command::Save(pref, value, reply) => {
                            let result = connection.and_then(|db| save(db, pref, value));
                            let _ = reply.send(result);
                        }
                    }
                }
            }).await;
        });
        Self(tx)
    }

    pub async fn load(&self, pref: Preference, legacy: Option<String>) -> Result<Option<String>, SettingsError> {
        let (tx, rx) = oneshot::channel();
        self.0.send(Command::Load(pref, legacy, tx)).map_err(|_| SettingsError::Unavailable)?;
        rx.await.map_err(|_| SettingsError::Unavailable)?
    }

    /// Enqueues immediately so consecutive UI selections save in selection order.
    pub fn save(&self, pref: Preference, value: &'static str) -> impl Future<Output = Result<(), SettingsError>> + 'static {
        let (tx, rx) = oneshot::channel();
        let queued = self.0.send(Command::Save(pref, value, tx)).is_ok();
        async move {
            if !queued {
                return Err(SettingsError::Unavailable);
            }
            rx.await.map_err(|_| SettingsError::Unavailable)?
        }
    }
}

fn open(path: PathBuf) -> Result<Connection, SettingsError> {
    let mut db = Connection::open(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: u32 = tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
    match version {
        0 => {
            tx.execute_batch("CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);")?;
            tx.pragma_update(None, "user_version", 1)?;
        }
        1 => {}
        other => return Err(SettingsError::UnsupportedSchema(other)),
    }
    tx.commit()?;
    Ok(db)
}

fn load(db: &mut Connection, pref: Preference, legacy: Option<&str>) -> Result<Option<String>, SettingsError> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(legacy) = legacy {
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO NOTHING",
            params![pref.key(), legacy],
        )?;
    }
    let value = tx.query_row("SELECT value FROM settings WHERE key = ?1", [pref.key()], |row| row.get(0)).optional()?;
    tx.commit()?;
    Ok(value)
}

fn save(db: &Connection, pref: Preference, value: &str) -> Result<(), SettingsError> {
    db.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![pref.key(), value],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn native_choice_wins_over_legacy_and_queued_writes_keep_their_order() {
        let store = SettingsStore::start(|| Some(PathBuf::from(":memory:")));
        assert_eq!(
            store.load(Preference::Language, Some("ko".into())).await.unwrap().as_deref(),
            Some("ko"),
        );

        let first = store.save(Preference::Language, "en");
        let last = store.save(Preference::Language, "ja");
        last.await.unwrap();
        first.await.unwrap();
        assert_eq!(
            store.load(Preference::Language, Some("ko".into())).await.unwrap().as_deref(),
            Some("ja"),
        );
        assert_eq!(store.load(Preference::Theme, None).await.unwrap(), None);
    }
}
