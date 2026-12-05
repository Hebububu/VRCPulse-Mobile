//! Sign-in state for the UI. The real work happens in `vrc-engine` (native builds) or a
//! demo stand-in (web preview); both expose the same async functions in `backend`.

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::me_state::{use_me, MeState};
use crate::mock::Status;

#[cfg(target_arch = "wasm32")]
#[path = "demo.rs"]
pub mod backend;
#[cfg(not(target_arch = "wasm32"))]
#[path = "native.rs"]
pub mod backend;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) mod secure_store;

/// The signed-in user as the UI needs it. Built from VRChat's current-user payload.
#[derive(Clone, PartialEq, Debug)]
pub struct Profile {
    pub id: String,
    pub display_name: String,
    pub status: Status,
    pub status_desc: String,
    pub pronouns: String,
    pub bio: String,
    pub bio_links: Vec<String>,
    pub two_factor_enabled: bool,
}

/// Second-factor methods the login screen can ask for.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // EmailOtp comes only from the native backend
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TwoFactorKind {
    /// Authenticator app
    Totp,
    /// Code sent by email
    EmailOtp,
    /// One-time recovery code
    Recovery,
}

impl TwoFactorKind {
    /// Recovery codes are 8 letters/digits (often shown as `xxxx-xxxx`); the others
    /// are 6 digits.
    pub fn is_valid(self, code: &str) -> bool {
        let compact: String = code.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        match self {
            Self::Recovery => compact.len() == 8 && compact.chars().all(|c| c.is_ascii_alphanumeric()),
            _ => compact.len() == 6 && compact.chars().all(|c| c.is_ascii_digit()),
        }
    }
}

/// Result of restoring the saved session at launch.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // the demo backend never restores
#[derive(Clone, PartialEq, Debug)]
pub enum Resumed {
    /// Nothing saved on this device.
    NoSession,
    /// A saved session was rejected by VRChat: ask the user to sign in again.
    Expired,
    SignedIn(Profile),
}

/// Result of submitting username and password.
#[derive(Clone, PartialEq, Debug)]
pub enum LoginStep {
    /// `persisted` is false when the device couldn't save the session.
    SignedIn { profile: Profile, persisted: bool },
    /// Methods in preference order; the first is shown by default.
    NeedsTwoFactor(Vec<TwoFactorKind>),
}

/// Why a sign-in or friends call failed, as the UI tells the user. Owned by the app,
/// not `vrc-engine`, so it builds for the web preview too; `native.rs` maps the
/// engine's errors onto it. State holds this, never text: views translate it with
/// `i18n::app_error_message` when they render, so a language switch re-translates it.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // most variants are native only
#[derive(Clone, PartialEq, Debug)]
pub enum AppError {
    /// VRChat's own message; empty means use ours.
    InvalidCredentials(String),
    CodeRejected,
    UnsupportedTwoFactor,
    SessionExpired,
    StoreLocked,
    StoreFailed,
    Network,
    RateLimited,
    RetryAfter(u64),
    SessionChanged,
    /// VRChat's own message (English), shown after a translated prefix.
    Server(String),
    Unexpected,
    NoSession,
    /// The VRChat client couldn't start (detail is logged, not shown).
    ClientStart,
    /// The engine task failed.
    Internal,
}

/// Why a second-factor submission failed.
#[derive(Clone, PartialEq, Debug)]
pub enum VerifyError {
    /// Stay on the code step (wrong code, network, ...).
    Retry(AppError),
    /// The pending challenge expired: go back to the password step.
    Restart(AppError),
}

/// What the login screen's error line shows: a form check or a backend failure.
#[derive(Clone, PartialEq, Debug)]
pub enum LoginError {
    MissingCredentials,
    InvalidCode(TwoFactorKind),
    Backend(AppError),
}

/// App-wide and login-screen messages about the session.
#[derive(Clone, PartialEq, Debug)]
pub enum Notice {
    /// Signed in, but the device couldn't save the session.
    NotSaved,
    /// No persistent secure store on this platform yet (iOS until its Keychain shim).
    MemoryOnly,
    SessionExpired,
    /// Restoring the saved session failed (offline, locked storage).
    RestoreFailed(AppError),
    SignOutFailed(AppError),
}

fn session_notice(persisted: bool) -> Option<Notice> {
    if !persisted {
        Some(Notice::NotSaved)
    } else if !backend::session_persists() {
        Some(Notice::MemoryOnly)
    } else {
        None
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum AuthStatus {
    /// Restoring a saved session at launch.
    Checking,
    /// Show the login screen. `notice` explains a failed restore (offline, locked
    /// storage) so the user can retry instead of retyping their password.
    SignedOut { notice: Option<Notice> },
    SignedIn(Profile),
}

impl AuthStatus {
    pub fn profile(&self) -> Option<&Profile> {
        match self {
            Self::SignedIn(p) => Some(p),
            _ => None,
        }
    }
}

/// Handle for reading and changing sign-in state from any component. Its signals and
/// tasks belong to the app root, so leaving a screen never cancels a sign-out half way.
#[derive(Clone, Copy, PartialEq)]
pub struct Auth {
    pub status: Signal<AuthStatus>,
    /// True while a sign-out is running; screens disable their Sign out rows.
    pub signing_out: Signal<bool>,
    /// App-wide message (failed sign-out, session not saved), shown by the tab shell.
    pub notice: Signal<Option<Notice>>,
    me: Signal<MeState>,
}

impl Auth {
    /// Re-runs the saved-session restore (launch, or the "Try again" button).
    pub fn resume(self) {
        let mut status = self.status;
        status.set(AuthStatus::Checking);
        spawn_forever(async move {
            match backend::resume().await {
                Ok(Resumed::SignedIn(profile)) => self.signed_in(profile, true),
                Ok(Resumed::NoSession) => status.set(AuthStatus::SignedOut { notice: None }),
                // Same message as a 401 mid-session, so an expired saved login never
                // drops the user on a blank login screen without saying why.
                Ok(Resumed::Expired) => status.set(AuthStatus::SignedOut { notice: Some(Notice::SessionExpired) }),
                Err(e) => status.set(AuthStatus::SignedOut { notice: Some(Notice::RestoreFailed(e)) }),
            }
        });
    }

    pub fn signed_in(self, profile: Profile, persisted: bool) {
        let (mut status, mut me, mut notice) = (self.status, self.me, self.notice);
        // A notice from an earlier session (failed sign-out, unsaved session) is stale.
        notice.set(session_notice(persisted));
        me.with_mut(|m| {
            m.name = profile.display_name.clone();
            m.status = profile.status;
            m.status_desc = profile.status_desc.clone();
            m.pronouns = profile.pronouns.clone();
            m.bio = profile.bio.clone();
            m.bio_links = profile.bio_links.clone();
        });
        status.set(AuthStatus::SignedIn(profile));
    }

    /// Signs out on the app root's task. On success the tab shell's guard sends the
    /// user to Login; if the saved session couldn't be removed the user stays signed
    /// in and sees why, rather than a sign-out that silently didn't happen.
    pub fn sign_out(self) {
        let (mut status, mut me, mut notice, mut signing_out) = (self.status, self.me, self.notice, self.signing_out);
        if signing_out() {
            return;
        }
        signing_out.set(true);
        spawn_forever(async move {
            match backend::logout().await {
                Ok(()) => {
                    notice.set(None);
                    me.set(MeState::default());
                    status.set(AuthStatus::SignedOut { notice: None });
                }
                Err(e) => notice.set(Some(Notice::SignOutFailed(e))),
            }
            signing_out.set(false);
        });
    }

    /// The server rejected the session (401) outside the login flow: forget it on
    /// this device and return to Login with an explanation. The remembered-device
    /// cookie survives, so signing in again can skip the second factor.
    pub fn session_expired(self) {
        let (mut status, mut me, mut notice, mut signing_out) = (self.status, self.me, self.notice, self.signing_out);
        if signing_out() {
            return;
        }
        signing_out.set(true);
        spawn_forever(async move {
            // The session is dead whatever happens here, so always leave for Login.
            if let Err(e) = backend::expire().await {
                dioxus::logger::tracing::warn!("couldn't forget the expired session: {e:?}");
            }
            notice.set(None);
            me.set(MeState::default());
            status.set(AuthStatus::SignedOut { notice: Some(Notice::SessionExpired) });
            signing_out.set(false);
        });
    }

    /// Drops the login screen's notice (expired session, failed restore) once the user
    /// starts a new sign-in, so it can't sit next to that attempt's own errors.
    pub fn clear_login_notice(self) {
        let mut status = self.status;
        if matches!(*status.peek(), AuthStatus::SignedOut { notice: Some(_) }) {
            status.set(AuthStatus::SignedOut { notice: None });
        }
    }
}

/// Provides [`Auth`] to the app and starts restoring the saved session. Call once in
/// `App`, after the profile provider.
pub fn use_auth_provider() -> Auth {
    let me = use_me();
    // Owned by the root scope, where `spawn_forever` tasks run, not by `App`.
    let auth = use_context_provider(|| Auth {
        status: Signal::new_in_scope(AuthStatus::Checking, ScopeId::ROOT),
        signing_out: Signal::new_in_scope(false, ScopeId::ROOT),
        notice: Signal::new_in_scope(None, ScopeId::ROOT),
        me,
    });
    use_hook(move || auth.resume());
    auth
}

pub fn use_auth() -> Auth {
    use_context::<Auth>()
}

#[cfg(test)]
mod tests {
    use super::TwoFactorKind;

    #[test]
    fn code_validation_boundaries() {
        assert!(TwoFactorKind::Totp.is_valid("123456"));
        assert!(!TwoFactorKind::Totp.is_valid("12345"));
        assert!(!TwoFactorKind::Totp.is_valid("1234567"));
        assert!(!TwoFactorKind::EmailOtp.is_valid("12a456"));
        assert!(!TwoFactorKind::EmailOtp.is_valid(""));
        assert!(TwoFactorKind::Recovery.is_valid("abcd-1234"));
        assert!(TwoFactorKind::Recovery.is_valid("abcd1234"));
        assert!(!TwoFactorKind::Recovery.is_valid("abcd-123"));
        assert!(!TwoFactorKind::Recovery.is_valid("abcd-12#4"));
    }
}
