//! Exactly one engine per process (design doc, workspace rules): one tokio runtime, one
//! [`Database`] and at most one [`AuthSession`]. Hosts call [`start_or_attach`]; a second caller gets
//! the running session. The cross-process `engine.lock` comes with the background
//! hosts (T12).
//!
//! Engine work runs on this runtime, not the host's executor, so a host (Dioxus UI,
//! JNI service, Swift task) never needs a tokio reactor of its own.

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use tokio::runtime::Runtime;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::auth::AuthSession;
use crate::database::Database;
use crate::ports::SecureStore;
use crate::social::{EngineSource, Host, Social};
use vrc_client::{ClientError, VrcClient};
use vrc_protocol::OffsetDateTime;

static RUNTIME: OnceLock<Runtime> = OnceLock::new();
static SESSION: OnceLock<Arc<AuthSession>> = OnceLock::new();
static DATABASE: OnceLock<Database> = OnceLock::new();

fn runtime() -> &'static Runtime {
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .thread_name("vrc-engine")
            .enable_all()
            .build()
            .expect("start engine runtime")
    })
}

/// Returns the process session, creating it on first call with the store `make_store`
/// returns. Later calls ignore `make_store`.
pub fn start_or_attach(make_store: impl FnOnce() -> Arc<dyn SecureStore>) -> Result<Arc<AuthSession>, ClientError> {
    if let Some(s) = SESSION.get() {
        return Ok(s.clone());
    }
    let session = Arc::new(AuthSession::new(VrcClient::new()?, make_store()));
    // If another thread won the race, use its session and drop ours.
    Ok(SESSION.get_or_init(|| session).clone())
}

/// The process's app database, created on first call. Later calls ignore `path`.
pub fn database(path: impl Fn() -> Option<PathBuf> + Send + 'static) -> &'static Database {
    DATABASE.get_or_init(|| Database::start(path))
}

/// Hosts see friend-state changes at most this often (eng review D11), so a busy
/// evening doesn't redraw the Friends tab on every event.
pub const UPDATE_INTERVAL: Duration = Duration::from_millis(250);

static SOCIAL: OnceLock<(Arc<Social>, watch::Receiver<u64>)> = OnceLock::new();

/// The process's friend-state service, created with the session on first call. The
/// receiver moves at most every [`UPDATE_INTERVAL`]; take a snapshot when it does.
pub fn social(
    make_store: impl FnOnce() -> Arc<dyn SecureStore>,
) -> Result<(Arc<Social>, watch::Receiver<u64>), ClientError> {
    if let Some((s, rx)) = SOCIAL.get() {
        return Ok((s.clone(), rx.clone()));
    }
    let session = start_or_attach(make_store)?;
    let (s, rx) = SOCIAL.get_or_init(|| {
        let host = Host { spawn: |f| drop(spawn(f)), now: OffsetDateTime::now_utc };
        let social = Social::new(Arc::new(EngineSource { session }), host);
        let rx = throttled(social.subscribe());
        (social, rx)
    });
    Ok((s.clone(), rx.clone()))
}

/// Forwards `source` changes, then stays quiet for [`UPDATE_INTERVAL`]; changes in
/// that window collapse into one.
fn throttled(mut source: watch::Receiver<u64>) -> watch::Receiver<u64> {
    let (tx, rx) = watch::channel(0u64);
    spawn(async move {
        while source.changed().await.is_ok() {
            tx.send_modify(|v| *v = v.wrapping_add(1));
            tokio::time::sleep(UPDATE_INTERVAL).await;
        }
    });
    rx
}

/// Runs engine work on the engine runtime. The handle can be awaited from any executor.
pub fn spawn<F>(fut: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    runtime().spawn(fut)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_second_host_gets_the_same_database() {
        use crate::settings::{load, save, Preference};
        save(database(|| Some(":memory:".into())), Preference::Theme, "dark").await.unwrap();
        let second = database(|| None);
        assert_eq!(load(second, Preference::Theme, None).await.unwrap().as_deref(), Some("dark"));
    }

    #[test]
    fn a_burst_of_changes_reaches_the_host_as_one_update_then_one_more() {
        let (tx, source) = watch::channel(0u64);
        let mut rx = throttled(source);
        let rx = spawn(async move {
            rx.mark_unchanged();
            tx.send_replace(1);
            rx.changed().await.unwrap();
            // Inside the quiet window: these collapse into one later update.
            for v in 2..10 {
                tx.send_replace(v);
            }
            tokio::time::sleep(UPDATE_INTERVAL / 2).await;
            assert!(!rx.has_changed().unwrap(), "no update inside the window");
            rx.changed().await.unwrap();
            tokio::time::sleep(UPDATE_INTERVAL * 2).await;
            assert!(!rx.has_changed().unwrap(), "the burst arrived as one update");
            drop(tx);
        });
        futures_block_on(rx).unwrap();
    }

    fn futures_block_on<F: Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
    }
}
