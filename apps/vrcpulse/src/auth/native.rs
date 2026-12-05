//! Native sign-in backed by `vrc-engine`. Engine calls run on the engine's own runtime
//! (`vrc_engine::global::spawn`) and are awaited from the UI task.

use std::future::Future;
use std::sync::Arc;

use vrc_engine::{global, AuthError, AuthSession, CurrentUser, Friend, Password, StoreError, TwoFactorMethod, User, UserStatus, World};
use vrc_protocol::{classify, image::shape_name, parse_timestamp, trust_rank, ImageShape};

use super::{secure_store, AppError, LoginStep, Profile, Resumed, TwoFactorKind, VerifyError};
use crate::i18n;
use crate::live_friends::{platform_label, BadgeInfo, Detail, FetchError, FriendsLoad, FullProfile, LivePerson, LivePlace, LiveWorld};
use crate::mock::Status;

fn session() -> Result<Arc<AuthSession>, AppError> {
    global::start_or_attach(secure_store::platform_store).map_err(|e| {
        dioxus::logger::tracing::warn!("couldn't start the VRChat client: {e}");
        AppError::ClientStart
    })
}

/// Every engine error, as the UI shows it. Exhaustive on purpose: a new engine
/// variant fails the build here instead of reaching the screen untranslated.
pub(crate) fn app_error(e: AuthError) -> AppError {
    match e {
        AuthError::InvalidCredentials(m) => AppError::InvalidCredentials(m),
        AuthError::CodeRejected(_) => AppError::CodeRejected,
        AuthError::UnsupportedTwoFactor(_) => AppError::UnsupportedTwoFactor,
        AuthError::SessionExpired => AppError::SessionExpired,
        AuthError::Store(StoreError::Unavailable(_)) => AppError::StoreLocked,
        AuthError::Store(StoreError::Failed(_)) => AppError::StoreFailed,
        AuthError::Network(_) => AppError::Network,
        AuthError::RateLimited => AppError::RateLimited,
        AuthError::RetryAfter(seconds) => AppError::RetryAfter(seconds),
        AuthError::SessionChanged => AppError::SessionChanged,
        AuthError::Server(m) => AppError::Server(m),
        AuthError::Unexpected => AppError::Unexpected,
        AuthError::NoSession => AppError::NoSession,
    }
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

/// Online and offline pages from `GET auth/user/friends`.
pub async fn friends_roster(on_online: impl FnOnce(FriendsLoad)) -> Result<FriendsLoad, FetchError> {
    let session = session().map_err(FetchError::Other)?;
    let (online_tx, online_rx) = futures_channel::oneshot::channel();
    let load = global::spawn(async move {
        session.friends_roster(|online| {
            let friends = online.friends.iter().cloned().map(|friend| live_person(friend, false)).collect();
            let _ = online_tx.send(FriendsLoad { friends, offline_error: None, truncated: online.truncated });
        }).await
    });
    if let Ok(online) = online_rx.await {
        on_online(online);
    }
    match load.await {
        Ok(Ok(roster)) => {
            log_payload_shapes(&roster.online);
            let mut friends: Vec<_> = roster.online.into_iter().map(|friend| live_person(friend, false)).collect();
            let offline_error = match roster.offline {
                Ok(offline) => {
                    friends.extend(offline.into_iter().map(|friend| live_person(friend, true)));
                    None
                }
                Err(error) => Some(app_error(error)),
            };
            Ok(FriendsLoad { friends, offline_error, truncated: roster.truncated })
        }
        Ok(Err(e)) => Err(fetch_error(e)),
        Err(_) => Err(FetchError::Other(AppError::Internal)),
    }
}

/// `GET users/{id}`: the person plus their full profile. `Ok(None)` for a 404.
pub async fn user(id: String) -> Result<Option<LivePerson>, FetchError> {
    match run_raw(|s| async move { s.user(&id).await }).await {
        Ok(Ok(found)) => Ok(found.map(person_from_user)),
        Ok(Err(e)) => Err(fetch_error(e)),
        Err(e) => Err(FetchError::Other(e)),
    }
}

/// `GET worlds/{id}` for each id (at most 3 in flight). One result per id that
/// finished; ids missing from the result count as failed.
pub async fn worlds(ids: Vec<String>) -> Vec<(String, Result<LiveWorld, FetchError>)> {
    match run_raw(|s| async move { Ok(s.worlds(ids).await) }).await {
        Ok(Ok(results)) => results.into_iter().map(|(id, r)| (id, r.map(live_world).map_err(fetch_error))).collect(),
        Ok(Err(_)) | Err(_) => Vec::new(),
    }
}

fn fetch_error(e: AuthError) -> FetchError {
    match e {
        AuthError::SessionExpired => FetchError::Expired,
        other => FetchError::Other(app_error(other)),
    }
}

/// Logs which picture URL shapes and profile fields the friends list carries: counts
/// and shape names only, never values. Settles design Open Questions 1 and 2 from a
/// device log (`adb logcat | Select-String "friends payload"`).
fn log_payload_shapes(friends: &[Friend]) {
    let shapes = |pick: fn(&Friend) -> &str| {
        let mut counts = [0usize; 3];
        for f in friends {
            let url = pick(f);
            if !url.is_empty() {
                counts[match classify(url) {
                    ImageShape::Sized => 0,
                    ImageShape::File => 1,
                    ImageShape::Other => 2,
                }] += 1;
            }
        }
        format!(
            "{}={} {}={} {}={}",
            shape_name(ImageShape::Sized),
            counts[0],
            shape_name(ImageShape::File),
            counts[1],
            shape_name(ImageShape::Other),
            counts[2]
        )
    };
    let has = |pick: fn(&Friend) -> bool| friends.iter().filter(|f| pick(f)).count();
    dioxus::logger::tracing::info!(
        "friends payload: n={} iconUrl[{}] picThumb[{}] userIcon[{}] profilePicOverride[{}] avatarThumb[{}] bio={} tags={} last_login={} pronouns={}",
        friends.len(),
        shapes(|f| &f.icon_url),
        shapes(|f| &f.profile_pic_override_thumbnail),
        shapes(|f| &f.user_icon),
        shapes(|f| &f.profile_pic_override),
        shapes(|f| &f.current_avatar_thumbnail_image_url),
        has(|f| !f.bio.is_empty()),
        has(|f| !f.tags.is_empty()),
        has(|f| !f.last_login.is_empty()),
        has(|f| !f.pronouns.is_empty()),
    );
}

fn live_person(f: Friend, offline: bool) -> LivePerson {
    LivePerson {
        place: if offline { LivePlace::Offline { last_seen: None } } else { LivePlace::from_location(f.location()) },
        thumb_url: f.thumb_url().map(str::to_string),
        platform: platform_label(&f.last_platform),
        status: if offline { Status::Offline } else { status(&f.status) },
        trust: trust_rank(&f.tags),
        last_login: parse_timestamp(&f.last_login),
        last_activity: parse_timestamp(&f.last_activity),
        id: f.id,
        display_name: f.display_name,
        status_description: f.status_description,
        favorite: false,
        bio: f.bio,
        bio_links: f.bio_links,
        pronouns: f.pronouns,
        detail: Detail::NotLoaded,
    }
}

fn person_from_user(u: User) -> LivePerson {
    let profile = FullProfile {
        date_joined: parse_timestamp(&u.date_joined),
        last_activity: parse_timestamp(&u.last_activity),
        badges: u.badges.iter().map(|b| BadgeInfo { name: b.badge_name.clone(), image_url: b.badge_image_url.clone() }).collect(),
    };
    LivePerson {
        place: LivePlace::from_location(vrc_protocol::Location::parse(&u.location)),
        thumb_url: u.thumb_url().map(str::to_string),
        platform: platform_label(&u.last_platform),
        status: status(&u.status),
        trust: trust_rank(&u.tags),
        last_login: parse_timestamp(&u.last_login),
        last_activity: profile.last_activity,
        id: u.id,
        display_name: u.display_name,
        status_description: u.status_description,
        favorite: false,
        bio: u.bio,
        bio_links: u.bio_links,
        pronouns: u.pronouns,
        detail: Detail::Ready { profile, fetched_at: i18n::now() },
    }
}

fn live_world(w: World) -> LiveWorld {
    LiveWorld { thumb_url: w.thumb_url().map(str::to_string), id: w.id, name: w.name }
}

fn status(s: &UserStatus) -> Status {
    match s {
        UserStatus::JoinMe => Status::JoinMe,
        UserStatus::AskMe => Status::AskMe,
        UserStatus::Busy => Status::Busy,
        UserStatus::Offline => Status::Offline,
        UserStatus::Active | UserStatus::Other(_) => Status::Online,
    }
}

fn profile(user: CurrentUser) -> Profile {
    Profile {
        status: status(&user.status),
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
