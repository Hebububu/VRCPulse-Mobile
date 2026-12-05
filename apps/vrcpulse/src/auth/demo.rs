//! Web design preview only: browsers can't send VRChat's session cookies cross-origin,
//! so the web build signs in locally. Any username/password works; the password
//! "2fa" asks for a code first, and any well-formed code but 000000 is accepted. To
//! preview error states, the password "wrong" fails as bad credentials and "offline"
//! as a network error. Nothing is sent anywhere.

use std::sync::{Arc, OnceLock};

use vrc_social::{watch, BoxFuture, Host, Social, Source};

use super::{AppError, LoginStep, Profile, Resumed, TwoFactorKind, VerifyError};
use crate::i18n;
use crate::live_friends::{self, BadgeInfo, Detail, FetchError, FriendsLoad, FullProfile, LivePerson, LiveWorld};
use crate::mock::{self, Status};

pub async fn resume() -> Result<Resumed, AppError> {
    Ok(Resumed::NoSession)
}

pub async fn login(username: String, password: String) -> Result<LoginStep, AppError> {
    match password.as_str() {
        "wrong" => return Err(AppError::InvalidCredentials(String::new())),
        "offline" => return Err(AppError::Network),
        _ => {}
    }
    if password == "2fa" {
        return Ok(LoginStep::NeedsTwoFactor(vec![TwoFactorKind::Totp, TwoFactorKind::Recovery]));
    }
    Ok(LoginStep::SignedIn { profile: demo_profile(&username), persisted: true })
}

pub async fn verify(_kind: TwoFactorKind, code: String) -> Result<(Profile, bool), VerifyError> {
    if code == "000000" {
        return Err(VerifyError::Retry(AppError::CodeRejected));
    }
    Ok((demo_profile("You"), true))
}

/// Friend data from `mock.rs`, run by the same `vrc-social` service the engine uses.
struct DemoSource;

impl Source for DemoSource {
    fn friends_roster(&self, _on_online: Box<dyn FnOnce(FriendsLoad) + Send>) -> BoxFuture<Result<FriendsLoad, FetchError>> {
        Box::pin(async { Ok(FriendsLoad { friends: live_friends::from_mock(mock::friends()), offline_error: None, truncated: false }) })
    }

    /// Any mock user, with a sample full profile.
    fn user(&self, id: String) -> BoxFuture<Result<Option<LivePerson>, FetchError>> {
        Box::pin(async move {
            Ok(mock::user(&id).map(|f| {
                let mut p = live_friends::mock_person(f);
                p.detail = Detail::Ready {
                    profile: FullProfile {
                        date_joined: vrc_protocol::parse_timestamp("2019-03-14"),
                        last_activity: p.last_login,
                        badges: vec![BadgeInfo { name: "Early Supporter".into(), image_url: String::new() }],
                    },
                    fetched_at: i18n::now(),
                };
                p
            }))
        })
    }

    fn worlds(&self, ids: Vec<String>) -> BoxFuture<Vec<(String, Result<LiveWorld, FetchError>)>> {
        Box::pin(async move {
            ids.into_iter()
                .filter_map(|id| {
                    let w = mock::world(&id)?;
                    Some((id, Ok(LiveWorld { id: w.id.to_string(), name: w.name.to_string(), thumb_url: None })))
                })
                .collect()
        })
    }
}

/// The demo's friend service. Updates aren't throttled: the demo data never changes
/// on its own.
pub fn social() -> Result<(Arc<Social>, watch::Receiver<u64>), AppError> {
    static SOCIAL: OnceLock<Arc<Social>> = OnceLock::new();
    let social = SOCIAL.get_or_init(|| {
        let host = Host { spawn: |f| wasm_bindgen_futures::spawn_local(f), now: i18n::now };
        Social::new(Arc::new(DemoSource), host)
    });
    Ok((social.clone(), social.subscribe()))
}

pub fn session_persists() -> bool {
    true
}

pub async fn logout() -> Result<(), AppError> {
    Ok(())
}

pub async fn expire() -> Result<(), AppError> {
    Ok(())
}

fn demo_profile(name: &str) -> Profile {
    Profile {
        id: "usr_demo".into(),
        display_name: name.trim().to_string(),
        status: Status::Online,
        status_desc: "chilling".into(),
        pronouns: String::new(),
        bio: "Hi! Mostly in JP worlds in the evening.".into(),
        bio_links: vec!["twitter.com/you".into()],
        two_factor_enabled: true,
    }
}
