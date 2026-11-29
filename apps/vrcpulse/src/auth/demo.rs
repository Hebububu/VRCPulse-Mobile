//! Web design preview only: browsers can't send VRChat's session cookies cross-origin,
//! so the web build signs in locally. Any username/password works; the password
//! "2fa" asks for a code first, and any well-formed code is accepted. Nothing is sent
//! anywhere.

use super::{LoginStep, Profile, TwoFactorKind};
use crate::mock::Status;

pub async fn resume() -> Result<Option<Profile>, String> {
    Ok(None)
}

pub async fn login(username: String, password: String) -> Result<LoginStep, String> {
    if password == "2fa" {
        return Ok(LoginStep::NeedsTwoFactor(vec![TwoFactorKind::Totp, TwoFactorKind::Recovery]));
    }
    Ok(LoginStep::SignedIn(demo_profile(&username)))
}

pub async fn verify(_kind: TwoFactorKind, _code: String) -> Result<Profile, String> {
    Ok(demo_profile("You"))
}

pub async fn logout() {}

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
