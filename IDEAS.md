# IDEAS

Ideas that may be built later. Nothing here is planned yet; when one is picked, move it
into `TODOS.md` at the right place in the build order.

## Friends

### Time together without the game log

**Idea:** Compare your own location (`user-location`) with each friend's (`friend-location`) over the websocket to record "times joined together" and "time together" from any device.

**Why it's interesting:** VRCX gets these only from the PC game log, so they are desktop-only there. VRCPulse could have them on a phone.

**Needs:** Live updates (TODOS step 10), the local database (step 3), the foreground service (step 28) and observation windows (D14). Only counts while VRCPulse is running and you're in VRChat on some device.

### Activity overlap

**Idea:** Show when you and a friend are usually online at the same time, using your own online history from the websocket instead of VRCX's game log.

**Needs:** The Activity tab (TODOS step 29).

### Previous instances from the feed

**Idea:** Rebuild a friend's "previous instances" list from recorded `friend-location` events (the per-friend feed) instead of the game log.

**Needs:** Per-friend feed (TODOS step 26).

### What to do with the mock's desktop-only stats

**Idea:** The mock profile (`views/user_detail.rs:92`, `:396-404`) shows "Play time", "Times joined together", "Time together" and "Show previous instances", which VRCX gets only from the game log. Either drop them when the mock page is retired (TODOS step 12) or replace them with the ideas above.

## Platforms

### iOS Keychain store for the session

**Idea:** A Keychain-backed `SecureStore` (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`) so iOS stays signed in across restarts like Android does.

**Context:** `platform_store()` in `apps/vrcpulse/src/auth/secure_store.rs` falls back to `MemoryStore` for iOS. Parent design task T16. Waiting on an iOS build of the app.
