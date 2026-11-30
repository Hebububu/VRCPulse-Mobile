//! Profiles and worlds for the friend-info slice (design: friend-info-and-persistent-login).

use std::sync::Arc;

use tokio::task::JoinSet;
use vrc_client::ClientError;
use vrc_protocol::{User, World};

use crate::auth::{AuthError, AuthSession};

/// Most world lookups in flight at once. VRChat publishes no rate limit for
/// `GET worlds/{id}`, so stay gentle.
pub const MAX_WORLD_LOOKUPS: usize = 3;

impl AuthSession {
    /// `GET users/{id}`. `Ok(None)` when VRChat says the user doesn't exist (404);
    /// 401 is `SessionExpired`.
    pub async fn user(&self, id: &str) -> Result<Option<User>, AuthError> {
        match self.client().get_user(id).await {
            Ok(user) => Ok(Some(user)),
            Err(ClientError::Api { status: 404, .. }) => Ok(None),
            Err(e) => Err(AuthError::from_client(e)),
        }
    }

    /// Looks up each world, at most [`MAX_WORLD_LOOKUPS`] at a time. Every id gets its
    /// own result, so one failure never hides the others. Results come back in the
    /// order the lookups finish.
    pub async fn worlds(self: Arc<Self>, ids: Vec<String>) -> Vec<(String, Result<World, AuthError>)> {
        let mut pending = ids.into_iter();
        let mut running = JoinSet::new();
        let mut done = Vec::new();
        let start = |running: &mut JoinSet<_>, id: String| {
            let session = self.clone();
            running.spawn(async move {
                let result = session.client().get_world(&id).await.map_err(AuthError::from_client);
                (id, result)
            });
        };
        for id in pending.by_ref().take(MAX_WORLD_LOOKUPS) {
            start(&mut running, id);
        }
        while let Some(joined) = running.join_next().await {
            // A panicked lookup loses its id; the caller treats missing ids as failed.
            if let Ok(result) = joined {
                done.push(result);
            }
            if let Some(id) = pending.next() {
                start(&mut running, id);
            }
        }
        done
    }
}
