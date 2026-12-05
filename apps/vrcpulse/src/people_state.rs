//! The UI's mirror of the friend-state service (eng review D2, TODOS step 6). The
//! service in `vrc-social` owns the people, the roster and the world cache; this store
//! only holds its latest snapshot in signals so views re-render, and forwards actions.
//! Native builds get the engine's service (updates coalesced to ~250 ms, D11); the web
//! preview runs the same service on demo data.

use std::sync::Arc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use vrc_social::Social;

pub use vrc_social::PeopleState;

use crate::auth::{backend, use_auth, Auth};
use crate::worlds_state::WorldsStore;

#[derive(Clone, Copy, PartialEq)]
pub struct PeopleStore {
    pub state: Signal<Arc<PeopleState>>,
    /// A friends fetch is in flight; the refresh button is disabled meanwhile.
    pub loading: Signal<bool>,
}

impl PeopleStore {
    /// The service, told who is signed in. If the VRChat client can't start, the error
    /// shows on the Friends tab (with its retry button) instead.
    fn service(mut self, auth: Auth) -> Option<Arc<Social>> {
        match backend::social() {
            Ok((social, _)) => {
                social.set_account(signed_in_id(auth));
                Some(social)
            }
            Err(e) => {
                let current = self.state.peek().as_ref().clone();
                self.state.set(Arc::new(PeopleState { error: Some(e), ..current }));
                None
            }
        }
    }

    /// Loads the list if it isn't loaded for the current user yet.
    pub fn ensure_loaded(self, auth: Auth) {
        if let Some(social) = self.service(auth) {
            social.ensure_loaded();
        }
    }

    /// Refetches. Ignored while a fetch is already running. `manual` (refresh or retry
    /// button) also retries world lookups that failed before.
    pub fn refresh(self, auth: Auth, manual: bool) {
        if let Some(social) = self.service(auth) {
            social.refresh(manual);
        }
    }

    /// Fetches a profile's detail when it is missing, failed or stale. For an id the
    /// service doesn't know yet, the whole person is fetched.
    pub fn open_profile(self, auth: Auth, id: String) {
        if let Some(social) = self.service(auth) {
            social.open_profile(id);
        }
    }
}

fn signed_in_id(auth: Auth) -> Option<String> {
    auth.status.peek().profile().map(|p| p.id.clone())
}

/// Copies each service snapshot into the signals, touching only the parts that changed,
/// and signs out when the service reports a 401.
fn mirror(people: PeopleStore, mut worlds: WorldsStore, auth: Auth) {
    let (mut state, mut loading) = (people.state, people.loading);
    spawn_forever(async move {
        let (social, mut updates) = match backend::social() {
            Ok(service) => service,
            Err(e) => {
                dioxus::logger::tracing::warn!("friend updates unavailable: {e:?}");
                return;
            }
        };
        let mut expired_seen = false;
        loop {
            let snap = social.snapshot();
            if !Arc::ptr_eq(&state.peek(), &snap.people) {
                state.set(snap.people);
            }
            if *loading.peek() != snap.loading {
                loading.set(snap.loading);
            }
            if !Arc::ptr_eq(&worlds.map.peek(), &snap.worlds) {
                worlds.map.set(snap.worlds);
            }
            if snap.session_expired && !expired_seen {
                auth.session_expired();
            }
            expired_seen = snap.session_expired;
            if updates.changed().await.is_err() {
                return;
            }
        }
    });
}

/// Call once in `App`, after the auth provider and `use_worlds_provider`.
pub fn use_people_provider(worlds: WorldsStore) -> PeopleStore {
    let auth = use_auth();
    let store = use_context_provider(|| PeopleStore {
        state: Signal::new_in_scope(Arc::default(), ScopeId::ROOT),
        loading: Signal::new_in_scope(false, ScopeId::ROOT),
    });
    use_hook(move || mirror(store, worlds, auth));
    // Signing out or switching accounts clears the service's state at once.
    use_effect(move || {
        let account = auth.status.read().profile().map(|p| p.id.clone());
        if let Ok((social, _)) = backend::social() {
            social.set_account(account);
        }
    });
    store
}

pub fn use_people() -> PeopleStore {
    use_context::<PeopleStore>()
}
