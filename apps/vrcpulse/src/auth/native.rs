//! Native sign-in backed by `vrc-engine`. Engine calls run on the engine's own runtime
//! (`vrc_engine::global::spawn`) and are awaited from the UI task.

use std::future::Future;
use std::sync::Arc;

use vrc_engine::{global, AuthError, AuthSession, CurrentUser, Password, TwoFactorMethod, UserStatus};

use super::{secure_store, LoginStep, Profile, TwoFactorKind, VerifyError};
use crate::mock::Status;

fn session() -> Result<Arc<AuthSession>, String> {
    global::start_or_attach(secure_store::platform_store).map_err(|e| format!("Couldn't start the VRChat client: {e}"))
}

/// Runs `f` against the session on the engine runtime.
async fn run_raw<T, F, Fut>(f: F) -> Result<Result<T, AuthError>, String>
where
    T: Send + 'static,
    F: FnOnce(Arc<AuthSession>) -> Fut,
    Fut: Future<Output = Result<T, AuthError>> + Send + 'static,
{
    let fut = f(session()?);
    global::spawn(fut).await.map_err(|_| "Something went wrong. Try again.".to_string())
}

async fn run<T, F, Fut>(f: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(Arc<AuthSession>) -> Fut,
    Fut: Future<Output = Result<T, AuthError>> + Send + 'static,
{
    run_raw(f).await?.map_err(|e| e.user_message())
}

pub async fn resume() -> Result<Option<Profile>, String> {
    run(|s| async move { s.resume().await }).await.map(|u| u.map(profile))
}

pub async fn login(username: String, password: String) -> Result<LoginStep, String> {
    let password = Password::new(password);
    let step = run(|s| async move { s.login(&username, password).await }).await?;
    Ok(match step {
        vrc_engine::LoginStep::SignedIn(signed) => LoginStep::SignedIn { persisted: signed.persisted, profile: profile(signed.user) },
        vrc_engine::LoginStep::NeedsTwoFactor(methods) => {
            LoginStep::NeedsTwoFactor(methods.iter().filter_map(kind).collect())
        }
    })
}

pub async fn verify(kind: TwoFactorKind, code: String) -> Result<(Profile, bool), VerifyError> {
    let method = match kind {
        TwoFactorKind::Totp => TwoFactorMethod::Totp,
        TwoFactorKind::EmailOtp => TwoFactorMethod::EmailOtp,
        TwoFactorKind::Recovery => TwoFactorMethod::Otp,
    };
    match run_raw(|s| async move { s.verify_two_factor(&method, &code).await }).await {
        Ok(Ok(signed)) => Ok((profile(signed.user), signed.persisted)),
        Ok(Err(e @ AuthError::SessionExpired)) => Err(VerifyError::Restart(e.user_message())),
        Ok(Err(e)) => Err(VerifyError::Retry(e.user_message())),
        Err(msg) => Err(VerifyError::Retry(msg)),
    }
}

pub async fn logout() -> Result<(), String> {
    run(|s| async move { s.logout().await }).await
}

fn kind(method: &TwoFactorMethod) -> Option<TwoFactorKind> {
    match method {
        TwoFactorMethod::Totp => Some(TwoFactorKind::Totp),
        TwoFactorMethod::EmailOtp => Some(TwoFactorKind::EmailOtp),
        TwoFactorMethod::Otp => Some(TwoFactorKind::Recovery),
        TwoFactorMethod::Other(_) => None,
    }
}

fn profile(user: CurrentUser) -> Profile {
    Profile {
        status: match user.status {
            UserStatus::JoinMe => Status::JoinMe,
            UserStatus::AskMe => Status::AskMe,
            UserStatus::Busy => Status::Busy,
            UserStatus::Offline => Status::Offline,
            UserStatus::Active | UserStatus::Other(_) => Status::Online,
        },
        id: user.id,
        display_name: user.display_name,
        status_desc: user.status_description,
        pronouns: user.pronouns,
        bio: user.bio,
        bio_links: user.bio_links,
        two_factor_enabled: user.two_factor_auth_enabled,
    }
}
