//! Online friends for the Friends tab (design: android-first-build Step 5).

use vrc_protocol::friends::MAX_PAGE;
use vrc_protocol::Friend;

use crate::auth::{AuthError, AuthSession};

/// Safety stop for paging: 20 × 100 = 2000 online friends.
pub const MAX_PAGES: u32 = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct OnlineFriends {
    pub friends: Vec<Friend>,
    /// True when the page cap was hit and more friends may exist. The UI shows the
    /// partial list with a note instead of failing.
    pub truncated: bool,
}

impl AuthSession {
    /// Every friend who is online in VRChat or on the website/app. Pages with
    /// `n = 100` until a page comes back short, up to [`MAX_PAGES`].
    /// `SessionExpired` (401) means the UI must sign out; a 403 is a plain error.
    pub async fn friends_online(&self) -> Result<OnlineFriends, AuthError> {
        let mut friends: Vec<Friend> = Vec::new();
        for page in 0..MAX_PAGES {
            let batch = self.client().friends_page(false, MAX_PAGE, page * MAX_PAGE).await.map_err(AuthError::from_client)?;
            let short = (batch.len() as u32) < MAX_PAGE;
            for f in batch {
                // Pages can shift while we read them; keep each friend once.
                if !friends.iter().any(|seen| seen.id == f.id) {
                    friends.push(f);
                }
            }
            if short {
                return Ok(OnlineFriends { friends, truncated: false });
            }
        }
        Ok(OnlineFriends { friends, truncated: true })
    }
}
