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
mod secure_store;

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
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Totp => "Enter the code from your authenticator app for",
            Self::EmailOtp => "Enter the code VRChat sent to the email address on the account",
            Self::Recovery => "Enter one of your saved recovery codes for",
        }
    }

    pub fn field_label(self) -> &'static str {
        match self {
            Self::Recovery => "Recovery code",
            _ => "Verification code",
        }
    }

    /// Label for the "use this method instead" button.
    pub fn switch_label(self) -> &'static str {
        match self {
            Self::Totp => "Use your authenticator app instead",
            Self::EmailOtp => "Use the code from your email instead",
            Self::Recovery => "Use a recovery code instead",
        }
    }

    /// Recovery codes are 8 letters/digits (often shown as `xxxx-xxxx`); the others
    /// are 6 digits.
    pub fn is_valid(self, code: &str) -> bool {
        let compact: String = code.chars().filter(|c| !c.is_whitespace() && *c != '-').collect();
        match self {
            Self::Recovery => compact.len() == 8 && compact.chars().all(|c| c.is_ascii_alphanumeric()),
            _ => compact.len() == 6 && compact.chars().all(|c| c.is_ascii_digit()),
        }
    }

    pub fn invalid_message(self) -> &'static str {
        match self {
            Self::Totp => "Enter the 6-digit code from your authenticator app.",
            Self::EmailOtp => "Enter the 6-digit code from the email.",
            Self::Recovery => "Enter an 8-character recovery code.",
        }
    }
}

/// Result of submitting username and password.
#[derive(Clone, PartialEq, Debug)]
pub enum LoginStep {
    /// `persisted` is false when the device couldn't save the session.
    SignedIn { profile: Profile, persisted: bool },
    /// Methods in preference order; the first is shown by default.
    NeedsTwoFactor(Vec<TwoFactorKind>),
}

/// Why a second-factor submission failed.
#[derive(Clone, PartialEq, Debug)]
pub enum VerifyError {
    /// Stay on the code step (wrong code, network, ...).
    Retry(String),
    /// The pending challenge expired: go back to the password step.
    Restart(String),
}

const NOT_SAVED: &str = "Signed in, but this device couldn't save the session. You'll need to sign in again next time.";
/// Shown while the platform has no persistent secure store yet (Android/iOS until T16).
const MEMORY_ONLY: &str = "Signed in until the app closes. You'll need to sign in again next time.";

const SESSION_EXPIRED: &str = "Your session expired. Sign in again.";

fn session_notice(persisted: bool) -> Option<String> {
    if !persisted {
        Some(NOT_SAVED.to_string())
    } else if !backend::session_persists() {
        Some(MEMORY_ONLY.to_string())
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
    SignedOut { notice: Option<String> },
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
    pub notice: Signal<Option<String>>,
    me: Signal<MeState>,
}

impl Auth {
    /// Re-runs the saved-session restore (launch, or the "Try again" button).
    pub fn resume(self) {
        let mut status = self.status;
        status.set(AuthStatus::Checking);
        spawn_forever(async move {
            match backend::resume().await {
                Ok(Some(profile)) => self.signed_in(profile, true),
                Ok(None) => status.set(AuthStatus::SignedOut { notice: None }),
                Err(msg) => status.set(AuthStatus::SignedOut { notice: Some(msg) }),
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
        self.sign_out_with(None);
    }

    /// The server rejected the session (401) outside the login flow: forget it on
    /// this device and return to Login with an explanation.
    pub fn session_expired(self) {
        self.sign_out_with(Some(SESSION_EXPIRED.to_string()));
    }

    /// Signs out; `login_notice` is shown on the login screen afterwards.
    fn sign_out_with(self, login_notice: Option<String>) {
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
                    status.set(AuthStatus::SignedOut { notice: login_notice });
                }
                Err(msg) => notice.set(Some(format!("Sign-out didn't finish: {msg}"))),
            }
            signing_out.set(false);
        });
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
