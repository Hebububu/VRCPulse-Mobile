//! World names and pictures for instance headers and profiles: the UI's mirror of the
//! friend-state service's world cache (`vrc_social::LookupCache`), filled by
//! `people_state::mirror`. Lookups start in the service (`GET worlds/{id}`, at most 3 at
//! a time in the engine).

use std::collections::HashMap;
use std::sync::Arc;

use dioxus::prelude::*;
use vrc_social::Entry;

use crate::live_friends::LiveWorld;

#[derive(Clone, Copy, PartialEq)]
pub struct WorldsStore {
    pub map: Signal<Arc<HashMap<String, Entry<LiveWorld>>>>,
}

impl WorldsStore {
    pub fn get(&self, id: &str) -> Option<LiveWorld> {
        match self.map.read().get(id) {
            Some(Entry::Ready(w)) => Some(w.clone()),
            _ => None,
        }
    }
}

/// Call once in `App`, before `use_people_provider`.
pub fn use_worlds_provider() -> WorldsStore {
    use_context_provider(|| WorldsStore { map: Signal::new_in_scope(Arc::default(), ScopeId::ROOT) })
}

pub fn use_worlds() -> WorldsStore {
    use_context::<WorldsStore>()
}
