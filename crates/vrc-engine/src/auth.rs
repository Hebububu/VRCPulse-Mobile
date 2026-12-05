//! Login state machine and session persistence (design doc §2).
//!
//! ```text
//!   resume() ──stored cookies──► GET auth/user ──ok──► SignedIn
//!      │                              └─401──► forget auth cookie ──► Expired
//!      └─nothing stored──► NoSession
//!
//!   login(user, pw) ──► SignedIn
//!          └──► NeedsTwoFactor(methods) ──verify(method, code)──► SignedIn
//!
//!   expire() ──401 mid-use──► forget auth cookie, keep twoFactorAuth ──► SignedOut
//!   logout() ──delete saved cookies──► PUT logout (best effort) ──► SignedOut
//!          └─store locked──► error, still signed in (retry later)
//! ```
//!
//! Only the `auth` and `twoFactorAuth` cookies are persisted, never the password.
//! Every operation holds one async lock, so a slow restore can't land after a
//! sign-out (or a sign-in) and undo it.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use tokio::sync::Mutex;
use vrc_client::{ClientError, Password, SessionCookies, VrcClient};
use vrc_protocol::{CurrentUser, LoginReply, TwoFactorMethod};

use crate::ports::{SecureStore, StoreError};

/// Secure-store key holding the session cookies.
pub const SESSION_KEY: &str = "vrchat.session";

/// A completed sign-in. `persisted` is false when VRChat accepted the sign-in but the
/// secure store couldn't save it: the session works now but won't survive a restart.
#[derive(Debug, Clone, PartialEq)]
pub struct SignedIn {
    pub user: CurrentUser,
    pub persisted: bool,
}

/// Outcome of restoring the saved session at launch.
#[derive(Debug, Clone, PartialEq)]
pub enum Resumed {
    /// Nothing saved on this device: show the login screen.
    NoSession,
    /// A session was saved but VRChat rejected it (401): the user must sign in again.
    Expired,
    SignedIn(Box<CurrentUser>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum LoginStep {
    SignedIn(Box<SignedIn>),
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
    /// The session (or a pending 2FA challenge) is gone: start again from the password.
    #[error("your session expired")]
    SessionExpired,
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("{0}")]
    Network(String),
    #[error("rate limited")]
    RateLimited,
    #[error("rate limited by VRChat; retry after {0} seconds")]
    RetryAfter(u64),
    #[error("the VRChat session changed while the request was in flight")]
    SessionChanged,
    /// A message from VRChat (or the HTTP status reason when it sent none).
    #[error("{0}")]
    Server(String),
    /// VRChat's reply couldn't be read. Parser detail stays out of the error because it
    /// can quote payload values.
    #[error("unexpected response")]
    Unexpected,
    /// VRChat accepted the sign-in but returned no session cookie.
    #[error("VRChat didn't return a session")]
    NoSession,
}

impl AuthError {
    pub(crate) fn from_client(e: ClientError) -> Self {
        match e {
            ClientError::AuthFailure(_) => Self::SessionExpired,
            ClientError::RateLimited => Self::RateLimited,
            ClientError::RetryAfter(seconds) => Self::RetryAfter(seconds),
            ClientError::SessionChanged => Self::SessionChanged,
            ClientError::Network(m) => Self::Network(m),
            ClientError::Api { message, .. } => Self::Server(message),
            // Parser text can quote payload values; keep it off the screen.
            ClientError::Decode(_) => Self::Unexpected,
        }
    }
}

/// The signed-in VRChat session. One per process; every host shares it.
pub struct AuthSession {
    client: VrcClient,
    store: Arc<dyn SecureStore>,
    /// Serializes resume / login / verify / logout.
    op: Mutex<()>,
    /// Set once VRChat accepted the second factor of the pending login, so a retry
    /// after a failed profile fetch doesn't spend the (possibly one-time) code again.
    code_accepted: AtomicBool,
    /// Bumped on every sign-in and sign-out, so work started for an older session can
    /// tell its result is stale (design doc R13).
    generation: AtomicU64,
}

impl AuthSession {
    pub fn new(client: VrcClient, store: Arc<dyn SecureStore>) -> Self {
        Self { client, store, op: Mutex::new(()), code_accepted: AtomicBool::new(false), generation: AtomicU64::new(0) }
    }

    pub fn client(&self) -> &VrcClient {
        &self.client
    }

    /// False when the session is kept in memory only and ends with the process.
    pub fn store_persistent(&self) -> bool {
        self.store.persistent()
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    /// Restores the stored session. `NoSession` and `Expired` both mean "show the login
    /// screen"; `Expired` also tells the user why. A locked secure store or a transient
    /// failure is an error, never a sign-out.
    pub async fn resume(&self) -> Result<Resumed, AuthError> {
        let _op = self.op.lock().await;
        let cookies = self.store_op(|s| s.load(SESSION_KEY)).await?.map(|s| SessionCookies::from_store_string(&s)).unwrap_or_default();
        let has_session = cookies.auth.is_some();
        // Keep a remembered-device cookie loaded even when signed out, so the next
        // login can skip the second factor.
        self.client.set_cookies(cookies);
        if !has_session {
            return Ok(Resumed::NoSession);
        }

        match self.client.current_user().await {
            Ok(user) => {
                // Already saved; a failed rewrite here only loses refreshed cookie values.
                self.signed_in().await?;
                Ok(Resumed::SignedIn(Box::new(user)))
            }
            Err(ClientError::AuthFailure(_)) => {
                self.client.clear_auth_cookie();
                // Best effort: if this write fails, the next launch gets the same 401.
                let _ = self.persist().await;
                Ok(Resumed::Expired)
            }
            Err(e) => Err(AuthError::from_client(e)),
        }
    }

    /// Starts a sign-in with username/email and password.
    pub async fn login(&self, username: &str, password: Password) -> Result<LoginStep, AuthError> {
        let _op = self.op.lock().await;
        self.client.clear_auth_cookie();
        self.code_accepted.store(false, Ordering::SeqCst);
        match self.client.login(username, &password).await {
            Ok(LoginReply::Authenticated(user)) => {
                let persisted = self.signed_in().await?;
                Ok(LoginStep::SignedIn(Box::new(SignedIn { user: *user, persisted })))
            }
            Ok(LoginReply::TwoFactorRequired(methods)) => {
                let (supported, other): (Vec<_>, Vec<_>) = methods.into_iter().partition(TwoFactorMethod::is_supported);
                if supported.is_empty() {
                    self.client.clear_auth_cookie();
                    Err(AuthError::UnsupportedTwoFactor(other.iter().map(|m| m.as_wire().to_string()).collect()))
                } else {
                    // The partial auth cookie is what the verify call authenticates with.
                    self.require_auth_cookie()?;
                    Ok(LoginStep::NeedsTwoFactor(supported))
                }
            }
            Err(ClientError::AuthFailure(message)) => Err(AuthError::InvalidCredentials(message)),
            Err(e) => Err(AuthError::from_client(e)),
        }
    }

    /// Completes a sign-in that returned [`LoginStep::NeedsTwoFactor`]. Calling it again
    /// after a failure past the code check only retries the profile fetch.
    pub async fn verify_two_factor(&self, method: &TwoFactorMethod, code: &str) -> Result<SignedIn, AuthError> {
        let _op = self.op.lock().await;
        if !self.code_accepted.load(Ordering::SeqCst) {
            match self.client.verify_two_factor(method, code).await {
                Ok(true) => self.code_accepted.store(true, Ordering::SeqCst),
                Ok(false) => return Err(AuthError::CodeRejected(String::new())),
                // A 401 here means the pending challenge itself is gone (SessionExpired),
                // not a wrong code; wrong codes come back as 400 or `verified: false`.
                Err(e) => return Err(AuthError::from_client(e)),
            }
        }
        let user = self.client.current_user().await.map_err(AuthError::from_client)?;
        // No session cookie after an accepted code can't be fixed by retrying the
        // profile fetch: start over from the password instead of looping here.
        let persisted = self.signed_in().await.map_err(|_| AuthError::SessionExpired);
        self.code_accepted.store(false, Ordering::SeqCst);
        Ok(SignedIn { user, persisted: persisted? })
    }

    /// Re-reads the current user. `SessionExpired` means the UI must go back to login.
    pub async fn current_user(&self) -> Result<CurrentUser, AuthError> {
        self.client.current_user().await.map_err(AuthError::from_client)
    }

    /// Forgets the session on this device first, then signs out on VRChat (best
    /// effort). If the saved cookies can't be deleted nothing else changes, so the
    /// user stays signed in and can retry instead of believing they signed out.
    pub async fn logout(&self) -> Result<(), AuthError> {
        let _op = self.op.lock().await;
        self.store_op(|s| s.delete(SESSION_KEY)).await?;
        let _ = self.client.logout().await;
        self.code_accepted.store(false, Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    /// VRChat rejected the session (401) mid-use. Unlike [`Self::logout`] this keeps the
    /// `twoFactorAuth` cookie, so signing in again on this device can skip the second
    /// factor, and sends no `PUT logout` (the session is already dead server side).
    /// Never fails: the session is unusable either way. If the store write fails, the
    /// next launch gets the same 401 and reports the expiry again.
    pub async fn expire(&self) {
        let _op = self.op.lock().await;
        self.client.clear_auth_cookie();
        self.code_accepted.store(false, Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
        let _ = self.persist().await;
    }

    /// Starts a new session generation and saves the cookies. Returns whether they
    /// were saved; a store failure doesn't undo a sign-in VRChat already accepted.
    /// Fails without an `auth` cookie: a user body alone is not a usable session.
    async fn signed_in(&self) -> Result<bool, AuthError> {
        self.require_auth_cookie()?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(self.persist().await.is_ok())
    }

    fn require_auth_cookie(&self) -> Result<(), AuthError> {
        if self.client.cookies().auth.is_some() {
            Ok(())
        } else {
            Err(AuthError::NoSession)
        }
    }

    async fn persist(&self) -> Result<(), StoreError> {
        let cookies = self.client.cookies();
        if cookies.is_empty() {
            self.store_op(|s| s.delete(SESSION_KEY)).await
        } else {
            let value = cookies.to_store_string();
            self.store_op(move |s| s.save(SESSION_KEY, &value)).await
        }
    }

    /// Runs a secure-store call on tokio's blocking pool: Keychain/Keystore calls can
    /// stall (an OS prompt, IPC) and must not hold one of the engine's worker threads.
    async fn store_op<T, F>(&self, f: F) -> Result<T, StoreError>
    where
        T: Send + 'static,
        F: FnOnce(&dyn SecureStore) -> Result<T, StoreError> + Send + 'static,
    {
        let store = self.store.clone();
        tokio::task::spawn_blocking(move || f(store.as_ref()))
            .await
            .map_err(|e| StoreError::Failed(e.to_string()))?
    }
}
