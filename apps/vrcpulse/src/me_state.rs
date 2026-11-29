//! The signed-in user's own profile, shared by Me, Edit profile, and Profile images.
//! Lives in memory only until the VRChat client is wired up.

use dioxus::prelude::*;

use crate::mock::Status;

#[derive(Clone, PartialEq, Debug)]
pub enum Background {
    Default,
    Solid(String),
    Gradient { top: String, bottom: String },
}

impl Background {
    /// CSS `background` value for previews.
    pub fn css(&self) -> String {
        match self {
            Background::Default => "var(--fill)".into(),
            Background::Solid(c) => c.clone(),
            Background::Gradient { top, bottom } => format!("linear-gradient({top}, {bottom})"),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct MeState {
    pub name: String,
    pub status: Status,
    pub status_desc: String,
    pub pronouns: String,
    pub bio: String,
    pub bio_links: Vec<String>,
    /// Gallery image ids; `None` uses the current avatar's image.
    pub icon: Option<&'static str>,
    pub banner: Option<&'static str>,
    pub background: Background,
}

impl Default for MeState {
    fn default() -> Self {
        Self {
            name: "You".into(),
            status: Status::Online,
            status_desc: "chilling".into(),
            pronouns: String::new(),
            bio: "Hi! Mostly in JP worlds in the evening.".into(),
            bio_links: vec!["twitter.com/you".into()],
            icon: None,
            banner: None,
            background: Background::Default,
        }
    }
}

/// Provides the profile signal to the app. Call once in `App`.
pub fn use_me_provider() -> Signal<MeState> {
    // Root-owned: sign-in and sign-out update it from `spawn_forever` tasks.
    use_context_provider(|| Signal::new_in_scope(MeState::default(), ScopeId::ROOT))
}

pub fn use_me() -> Signal<MeState> {
    use_context::<Signal<MeState>>()
}
