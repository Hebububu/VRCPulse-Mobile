//! Web design preview only: browsers can't send VRChat's session cookies cross-origin,
//! so the web build signs in locally. Any username/password works; the password
//! "2fa" asks for a code first, and any well-formed code but 000000 is accepted. To
//! preview error states, the password "wrong" fails as bad credentials and "offline"
//! as a network error. Nothing is sent anywhere.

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

pub async fn friends_roster(_on_online: impl FnOnce(FriendsLoad)) -> Result<FriendsLoad, FetchError> {
    Ok(FriendsLoad { friends: live_friends::from_mock(mock::friends()), offline_error: None, truncated: false })
}

/// Any mock user, with a sample full profile.
pub async fn user(id: String) -> Result<Option<LivePerson>, FetchError> {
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
}

pub async fn worlds(ids: Vec<String>) -> Vec<(String, Result<LiveWorld, FetchError>)> {
    ids.into_iter()
        .filter_map(|id| {
            let w = mock::world(&id)?;
            Some((id, Ok(LiveWorld { id: w.id.to_string(), name: w.name.to_string(), thumb_url: None })))
        })
        .collect()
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
