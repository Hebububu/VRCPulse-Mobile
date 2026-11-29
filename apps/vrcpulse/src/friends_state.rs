//! Online-friends list for the Friends tab. Owned by the app root, so switching tabs
//! keeps the list and a fetch in flight still lands.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::auth::{backend, Auth};
use crate::live_friends::{FriendsError, LiveFriend};

#[derive(Clone, Copy, PartialEq)]
pub struct FriendsStore {
    /// `None` until the first successful fetch for the signed-in user.
    pub list: Signal<Option<Vec<LiveFriend>>>,
    /// A fetch is in flight; the refresh button is disabled meanwhile.
    pub loading: Signal<bool>,
    /// Last fetch failed; the previous list (if any) stays on screen.
    pub error: Signal<Option<crate::auth::AppError>>,
    /// The page cap was hit and the list may be incomplete.
    pub truncated: Signal<bool>,
    /// Profile id the list belongs to, so another account never sees it.
    owner: Signal<Option<String>>,
}

impl FriendsStore {
    /// Loads the list if it isn't loaded for the current user yet.
    pub fn ensure_loaded(mut self, auth: Auth) {
        let current = signed_in_id(auth);
        if *self.owner.peek() != current {
            self.list.set(None);
            self.error.set(None);
            self.truncated.set(false);
            self.owner.set(current);
        }
        if self.list.peek().is_none() && self.error.peek().is_none() {
            self.refresh(auth);
        }
    }

    /// Refetches. Ignored while a fetch is already running.
    pub fn refresh(self, auth: Auth) {
        let (mut list, mut loading, mut error, mut truncated) = (self.list, self.loading, self.error, self.truncated);
        if *loading.peek() {
            return;
        }
        let Some(started_for) = signed_in_id(auth) else {
            return;
        };
        loading.set(true);
        spawn_forever(async move {
            let result = backend::friends_online().await;
            loading.set(false);
            // Signed out or switched accounts while loading: drop the result.
            if signed_in_id(auth).as_ref() != Some(&started_for) || *self.owner.peek() != Some(started_for) {
                return;
            }
            match result {
                Ok(load) => {
                    list.set(Some(load.friends));
                    truncated.set(load.truncated);
                    error.set(None);
                }
                Err(FriendsError::Expired) => {
                    list.set(None);
                    auth.session_expired();
                }
                Err(FriendsError::Other(e)) => error.set(Some(e)),
            }
        });
    }
}

fn signed_in_id(auth: Auth) -> Option<String> {
    auth.status.peek().profile().map(|p| p.id.clone())
}

/// Call once in `App`.
pub fn use_friends_provider() -> FriendsStore {
    use_context_provider(|| FriendsStore {
        list: Signal::new_in_scope(None, ScopeId::ROOT),
        loading: Signal::new_in_scope(false, ScopeId::ROOT),
        error: Signal::new_in_scope(None, ScopeId::ROOT),
        truncated: Signal::new_in_scope(false, ScopeId::ROOT),
        owner: Signal::new_in_scope(None, ScopeId::ROOT),
    })
}

pub fn use_friends() -> FriendsStore {
    use_context::<FriendsStore>()
}
