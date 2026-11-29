//! Login state machine and session persistence (design doc §2).
//!
//! ```text
//!   resume() ──stored cookies──► GET auth/user ──ok──► SignedIn
//!      │                              └─401──► forget auth cookie ──► SignedOut
//!      └─nothing stored──► SignedOut
//!
//!   login(user, pw) ──► SignedIn
//!          └──► NeedsTwoFactor(methods) ──verify(method, code)──► SignedIn
//! ```
//!
//! Only the `auth` and `twoFactorAuth` cookies are persisted, never the password.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use vrc_client::{ClientError, Password, SessionCookies, VrcClient};
use vrc_protocol::{CurrentUser, LoginReply, TwoFactorMethod};

use crate::ports::{SecureStore, StoreError};

/// Secure-store key holding the session cookies.
pub const SESSION_KEY: &str = "vrchat.session";

#[derive(Debug, Clone, PartialEq)]
pub enum LoginStep {
    SignedIn(Box<CurrentUser>),
    /// Supported methods only, in preference order (authenticator, email, recovery).
    NeedsTwoFactor(Vec<TwoFactorMethod>),
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum AuthError {
    #[error("{0}")]
    InvalidCredentials(String),
    #[error("{0}")]
    CodeRejected(String),
    /// VRChat asked only for second factors this build can't verify (e.g. passkey).
    #[error("unsupported two-factor method: {0:?}")]
    UnsupportedTwoFactor(Vec<String>),
    #[error("your session expired")]
    SessionExpired,
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("{0}")]
    Network(String),
    #[error("rate limited")]
    RateLimited,
    #[error("{0}")]
    Server(String),
}

impl AuthError {
    /// Short sentence for the login screen.
    pub fn user_message(&self) -> String {
        match self {
            Self::InvalidCredentials(m) if !m.is_empty() => m.clone(),
            Self::InvalidCredentials(_) => "Wrong username or password.".into(),
            Self::CodeRejected(_) => "That code didn't work. Check it and try again.".into(),
            Self::UnsupportedTwoFactor(_) => {
                "Your account only offers a sign-in method VRCPulse doesn't support yet. Turn on an authenticator app or email codes in VRChat.".into()
            }
            Self::SessionExpired => "Your session expired. Sign in again.".into(),
            Self::Store(StoreError::Unavailable(_)) => "Secure storage is locked. Unlock your phone and try again.".into(),
            Self::Store(StoreError::Failed(_)) => "Couldn't save your session securely on this device.".into(),
            Self::Network(_) => "Can't reach VRChat. Check your connection and try again.".into(),
            Self::RateLimited => "VRChat is limiting requests. Wait a minute and try again.".into(),
            Self::Server(m) => format!("VRChat returned an error: {m}"),
        }
    }

    fn from_client(e: ClientError) -> Self {
        match e {
            ClientError::AuthFailure(_) => Self::SessionExpired,
            ClientError::RateLimited => Self::RateLimited,
            ClientError::Network(m) => Self::Network(m),
            ClientError::Api { message, .. } => Self::Server(message),
            ClientError::Decode(m) => Self::Server(m),
        }
    }
}

/// The signed-in VRChat session. One per process; every host shares it.
pub struct AuthSession {
    client: VrcClient,
    store: Arc<dyn SecureStore>,
    /// Bumped on every sign-in and sign-out, so work started for an older session can
    /// tell its result is stale (design doc R13).
    generation: AtomicU64,
}

impl AuthSession {
    pub fn new(client: VrcClient, store: Arc<dyn SecureStore>) -> Self {
        Self { client, store, generation: AtomicU64::new(0) }
    }

    pub fn client(&self) -> &VrcClient {
        &self.client
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    /// Restores the stored session. `Ok(None)` means "show the login screen".
    /// A locked secure store is an error, not a sign-out.
    pub async fn resume(&self) -> Result<Option<CurrentUser>, AuthError> {
        let cookies = self.store.load(SESSION_KEY)?.map(|s| SessionCookies::from_store_string(&s)).unwrap_or_default();
        let has_session = cookies.auth.is_some();
        // Keep a remembered-device cookie loaded even when signed out, so the next
        // login can skip the second factor.
        self.client.set_cookies(cookies);
        if !has_session {
            return Ok(None);
        }

        match self.client.current_user().await {
            Ok(user) => {
                self.signed_in()?;
                Ok(Some(user))
            }
            Err(ClientError::AuthFailure(_)) => {
                self.client.clear_auth_cookie();
                self.persist()?;
                Ok(None)
            }
            Err(e) => Err(AuthError::from_client(e)),
        }
    }

    /// Starts a sign-in with username/email and password.
    pub async fn login(&self, username: &str, password: Password) -> Result<LoginStep, AuthError> {
        self.client.clear_auth_cookie();
        match self.client.login(username, &password).await {
            Ok(LoginReply::Authenticated(user)) => {
                self.signed_in()?;
                Ok(LoginStep::SignedIn(user))
            }
            Ok(LoginReply::TwoFactorRequired(methods)) => {
                let (supported, other): (Vec<_>, Vec<_>) = methods.into_iter().partition(TwoFactorMethod::is_supported);
                if supported.is_empty() {
                    self.client.clear_auth_cookie();
                    Err(AuthError::UnsupportedTwoFactor(other.iter().map(|m| m.as_wire().to_string()).collect()))
                } else {
                    Ok(LoginStep::NeedsTwoFactor(supported))
                }
            }
            Err(ClientError::AuthFailure(message)) => Err(AuthError::InvalidCredentials(message)),
            Err(e) => Err(AuthError::from_client(e)),
        }
    }

    /// Completes a sign-in that returned [`LoginStep::NeedsTwoFactor`].
    pub async fn verify_two_factor(&self, method: &TwoFactorMethod, code: &str) -> Result<CurrentUser, AuthError> {
        match self.client.verify_two_factor(method, code).await {
            Ok(true) => {}
            Ok(false) => return Err(AuthError::CodeRejected(String::new())),
            Err(ClientError::AuthFailure(message)) => return Err(AuthError::CodeRejected(message)),
            Err(e) => return Err(AuthError::from_client(e)),
        }
        let user = self.client.current_user().await.map_err(AuthError::from_client)?;
        self.signed_in()?;
        Ok(user)
    }

    /// Re-reads the current user. `SessionExpired` means the UI must go back to login.
    pub async fn current_user(&self) -> Result<CurrentUser, AuthError> {
        self.client.current_user().await.map_err(AuthError::from_client)
    }

    /// Signs out on VRChat (best effort) and forgets both cookies on this device.
    pub async fn logout(&self) -> Result<(), AuthError> {
        let _ = self.client.logout().await;
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.store.delete(SESSION_KEY)?;
        Ok(())
    }

    /// Saves the now-valid cookies and starts a new session generation.
    fn signed_in(&self) -> Result<(), StoreError> {
        self.persist()?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn persist(&self) -> Result<(), StoreError> {
        let cookies = self.client.cookies();
        if cookies.is_empty() {
            self.store.delete(SESSION_KEY)
        } else {
            self.store.save(SESSION_KEY, &cookies.to_store_string())
        }
    }
}
