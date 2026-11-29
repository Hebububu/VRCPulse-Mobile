//! Exactly one engine per process (design doc, workspace rules): one tokio runtime and
//! at most one [`AuthSession`]. Hosts call [`start_or_attach`]; a second caller gets
//! the running session. The cross-process `engine.lock` comes with the background
//! hosts (T12).
//!
//! Engine work runs on this runtime, not the host's executor, so a host (Dioxus UI,
//! JNI service, Swift task) never needs a tokio reactor of its own.

use std::future::Future;
use std::sync::{Arc, OnceLock};

use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use crate::auth::AuthSession;
use crate::ports::SecureStore;
use vrc_client::{ClientError, VrcClient};

static RUNTIME: OnceLock<Runtime> = OnceLock::new();
static SESSION: OnceLock<Arc<AuthSession>> = OnceLock::new();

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

/// Runs engine work on the engine runtime. The handle can be awaited from any executor.
pub fn spawn<F>(fut: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    runtime().spawn(fut)
}
