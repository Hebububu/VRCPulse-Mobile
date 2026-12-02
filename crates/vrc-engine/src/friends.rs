//! Online friends for the Friends tab (design: android-first-build Step 5).

use std::collections::HashSet;

use vrc_protocol::friends::MAX_PAGE;
use vrc_protocol::Friend;

use crate::auth::{AuthError, AuthSession};

/// Safety stop for paging: 20 × 100 = 2000 online friends.
pub const MAX_PAGES: u32 = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct OnlineFriends {
    pub friends: Vec<Friend>,
    /// True when the page cap was hit or some entries could not be decoded.
    pub truncated: bool,
}

pub struct FriendRoster {
    pub online: Vec<Friend>,
    pub offline: Result<Vec<Friend>, AuthError>,
    pub truncated: bool,
}

impl AuthSession {
    /// Every friend who is online in VRChat or on the website/app. Pages with
    /// `n = 100` until a page comes back short, up to [`MAX_PAGES`].
    /// `SessionExpired` (401) means the UI must sign out; a 403 is a plain error.
    pub async fn friends_online(&self) -> Result<OnlineFriends, AuthError> {
        self.load_friend_pages(false).await
    }

    /// Keep the two sources separate: "offline" on the online page means active on
    /// the website. If a friend moves between pages, the online entry takes priority.
    pub async fn friends_roster(&self, on_online: impl FnOnce(&OnlineFriends)) -> Result<FriendRoster, AuthError> {
        let generation = self.generation();
        let online = self.load_friend_pages(false).await?;
        if generation != self.generation() {
            return Err(AuthError::SessionChanged);
        }
        on_online(&online);
        let offline = self.load_friend_pages(true).await;
        if generation != self.generation() {
            return Err(AuthError::SessionChanged);
        }
        let mut truncated = online.truncated;
        let offline = match offline {
            Ok(mut load) => {
                let online_ids: HashSet<_> = online.friends.iter().map(|friend| friend.id.as_str()).collect();
                load.friends.retain(|friend| !online_ids.contains(friend.id.as_str()));
                truncated |= load.truncated;
                Ok(load.friends)
            }
            Err(error @ (AuthError::SessionExpired | AuthError::SessionChanged)) => return Err(error),
            Err(error) => Err(error),
        };
        Ok(FriendRoster {
            online: online.friends,
            offline,
            truncated,
        })
    }

    async fn load_friend_pages(&self, offline: bool) -> Result<OnlineFriends, AuthError> {
        let mut friends: Vec<Friend> = Vec::new();
        let mut seen = HashSet::new();
        let mut skipped_rows = false;
        for page in 0..MAX_PAGES {
            let batch = self.client().friends_page(offline, MAX_PAGE, page * MAX_PAGE).await.map_err(AuthError::from_client)?;
            let short = batch.raw_len < MAX_PAGE as usize;
            skipped_rows |= batch.friends.len() < batch.raw_len;
            for f in batch.friends {
                // Pages can shift while we read them; keep each friend once.
                if seen.insert(f.id.clone()) {
                    friends.push(f);
                }
            }
            if short {
                return Ok(OnlineFriends { friends, truncated: skipped_rows });
            }
        }
        Ok(OnlineFriends { friends, truncated: true })
    }
}
