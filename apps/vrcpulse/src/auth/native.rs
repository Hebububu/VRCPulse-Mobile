//! Native sign-in backed by `vrc-engine`. Engine calls run on the engine's own runtime
//! (`vrc_engine::global::spawn`) and are awaited from the UI task.

use std::future::Future;
use std::sync::Arc;

use vrc_engine::social::{watch, Social};
use vrc_engine::{global, AuthError, AuthSession, CurrentUser, Password, TwoFactorMethod};

use super::{secure_store, AppError, LoginStep, Profile, Resumed, TwoFactorKind, VerifyError};
use crate::mock::Status;

fn session() -> Result<Arc<AuthSession>, AppError> {
    global::start_or_attach(secure_store::platform_store).map_err(|e| {
        dioxus::logger::tracing::warn!("couldn't start the VRChat client: {e}");
        AppError::ClientStart
    })
}

/// Every engine error, as the UI shows it (mapping lives in the engine).
pub(crate) use vrc_engine::social::app_error;

/// The engine's friend-state service and its coalesced update channel.
pub fn social() -> Result<(Arc<Social>, watch::Receiver<u64>), AppError> {
    global::social(secure_store::platform_store).map_err(|e| {
        dioxus::logger::tracing::warn!("couldn't start the VRChat client: {e}");
        AppError::ClientStart
    })
}

/// Runs `f` against the session on the engine runtime.
async fn run_raw<T, F, Fut>(f: F) -> Result<Result<T, AuthError>, AppError>
where
    T: Send + 'static,
    F: FnOnce(Arc<AuthSession>) -> Fut,
    Fut: Future<Output = Result<T, AuthError>> + Send + 'static,
{
    let fut = f(session()?);
    global::spawn(fut).await.map_err(|_| AppError::Internal)
}

async fn run<T, F, Fut>(f: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(Arc<AuthSession>) -> Fut,
    Fut: Future<Output = Result<T, AuthError>> + Send + 'static,
{
    run_raw(f).await?.map_err(app_error)
}

pub async fn resume() -> Result<Resumed, AppError> {
    Ok(match run(|s| async move { s.resume().await }).await? {
        vrc_engine::Resumed::NoSession => Resumed::NoSession,
        vrc_engine::Resumed::Expired => Resumed::Expired,
        vrc_engine::Resumed::SignedIn(user) => Resumed::SignedIn(profile(*user)),
    })
}

pub async fn login(username: String, password: String) -> Result<LoginStep, AppError> {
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
        Ok(Err(e @ AuthError::SessionExpired)) => Err(VerifyError::Restart(app_error(e))),
        Ok(Err(e)) => Err(VerifyError::Retry(app_error(e))),
        Err(e) => Err(VerifyError::Retry(e)),
    }
}

/// False on platforms whose secure-store shim isn't built yet (Android, iOS: T16),
/// where the session is in memory and ends when the app closes.
pub fn session_persists() -> bool {
    session().map(|s| s.store_persistent()).unwrap_or(true)
}

pub async fn logout() -> Result<(), AppError> {
    run(|s| async move { s.logout().await }).await
}

/// The session was rejected mid-use: forget it but keep the remembered device.
pub async fn expire() -> Result<(), AppError> {
    run(|s| async move {
        s.expire().await;
        Ok(())
    })
    .await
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
        status: Status::from_user_status(&user.status),
        id: user.id,
        display_name: user.display_name,
        status_desc: user.status_description,
        pronouns: user.pronouns,
        bio: user.bio,
        bio_links: user.bio_links,
        two_factor_enabled: user.two_factor_auth_enabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::tests::resolve;
    use crate::i18n::{app_error_message, AppLocale};
    use vrc_engine::StoreError;

    // Test 6 (native half): every engine error reaches the screen as translated text.
    #[test]
    fn every_engine_error_maps_to_translated_text() {
        let errors = [
            AuthError::InvalidCredentials(String::new()),
            AuthError::InvalidCredentials("Invalid Username/Email or Password".into()),
            AuthError::CodeRejected("bad".into()),
            AuthError::UnsupportedTwoFactor(vec!["passkey".into()]),
            AuthError::SessionExpired,
            AuthError::Store(StoreError::Unavailable("locked".into())),
            AuthError::Store(StoreError::Failed("broken".into())),
            AuthError::Network("timeout".into()),
            AuthError::RateLimited,
            AuthError::Server("Forbidden".into()),
            AuthError::Unexpected,
            AuthError::NoSession,
        ];
        for e in errors {
            let msg = app_error_message(&app_error(e.clone()));
            for locale in AppLocale::ALL {
                assert!(!resolve(locale, &msg).trim().is_empty(), "{e:?} in {locale:?}");
            }
        }
        assert_eq!(app_error(AuthError::Store(StoreError::Failed("x".into()))), AppError::StoreFailed);
        assert_eq!(app_error(AuthError::Network("x".into())), AppError::Network);
    }
}
