//! Friend state (eng review D2): the pure core lives in `vrc-social` so the web preview
//! can run it too; this module adds the VRChat-backed [`EngineSource`] and the mapping
//! of engine errors onto what the UI shows. The process-wide service is in
//! [`crate::global::social`].

use std::sync::Arc;

use vrc_protocol::image::shape_name;
use vrc_protocol::{classify, Friend, ImageShape, OffsetDateTime};

pub use vrc_social::*;

use crate::auth::{AuthError, AuthSession};
use crate::ports::StoreError;

/// Every engine error, as the UI shows it. Exhaustive on purpose: a new engine variant
/// fails the build here instead of reaching the screen untranslated.
pub fn app_error(e: AuthError) -> AppError {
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

/// 401 means "sign out"; everything else keeps what's on screen.
pub fn fetch_error(e: AuthError) -> FetchError {
    match e {
        AuthError::SessionExpired => FetchError::Expired,
        other => FetchError::Other(app_error(other)),
    }
}

/// Friend data from VRChat through the signed-in session.
pub struct EngineSource {
    pub session: Arc<AuthSession>,
}

impl Source for EngineSource {
    fn friends_roster(&self, on_online: Box<dyn FnOnce(FriendsLoad) + Send>) -> BoxFuture<Result<FriendsLoad, FetchError>> {
        let session = self.session.clone();
        Box::pin(async move {
            let roster = session
                .friends_roster(|online| {
                    let friends = online.friends.iter().cloned().map(|f| LivePerson::from_friend(f, false)).collect();
                    on_online(FriendsLoad { friends, offline_error: None, truncated: online.truncated });
                })
                .await
                .map_err(fetch_error)?;
            log_payload_shapes(&roster.online);
            let mut friends: Vec<_> = roster.online.into_iter().map(|f| LivePerson::from_friend(f, false)).collect();
            let offline_error = match roster.offline {
                Ok(offline) => {
                    friends.extend(offline.into_iter().map(|f| LivePerson::from_friend(f, true)));
                    None
                }
                Err(error) => Some(app_error(error)),
            };
            Ok(FriendsLoad { friends, offline_error, truncated: roster.truncated })
        })
    }

    fn user(&self, id: String) -> BoxFuture<Result<Option<LivePerson>, FetchError>> {
        let session = self.session.clone();
        Box::pin(async move {
            let found = session.user(&id).await.map_err(fetch_error)?;
            Ok(found.map(|u| LivePerson::from_user(u, OffsetDateTime::now_utc())))
        })
    }

    fn worlds(&self, ids: Vec<String>) -> BoxFuture<Vec<(String, Result<LiveWorld, FetchError>)>> {
        let session = self.session.clone();
        Box::pin(async move {
            let results = session.worlds(ids).await;
            results.into_iter().map(|(id, r)| (id, r.map(LiveWorld::from_world).map_err(fetch_error))).collect()
        })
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
    tracing::info!(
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
