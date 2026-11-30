# TODOS

## Friends

### Live updates over VRChat's WebSocket (slice 2)

**What:** Keep the Friends tab and open profiles current without the refresh button: connect to VRChat's WebSocket pipeline and apply `friend-online`, `friend-offline`, `friend-location`, `friend-update` and `friend-active` events to `PeopleStore`.

**Why:** Today the list only changes when you pull refresh, so "Bob just joined Alice's instance" is invisible until then. Live presence is the core of a companion app and the base for alerts.

**Context:** Chosen as the next slice in /office-hours (2026-11-30). `PeopleStore` (`apps/vrcpulse/src/people_state.rs`) is keyed by id for exactly this: an event upserts one `LivePerson` and keeps its loaded `detail`. New world ids from `friend-location` go through `WorldsStore::request` (`worlds_state.rs`). Pieces: `GET auth` pipeline token (`VrcClient::pipeline_token` already exists), a WebSocket client with the honest User-Agent and `webpki-roots`/platform verifier on mobile, event parsing with an `Unknown` arm in `vrc-protocol`, reconnect with backoff, and a full friends refetch after every reconnect so missed events can't leave stale presence. Start with /office-hours or /plan-eng-review on a short design.

**Effort:** L
**Priority:** P1
**Depends on:** None (friend-info slice landed in 2f752eb).

### Social actions on live profiles

**What:** Request invite, invite, join, favorite friends, and VRChat notes on live profiles; bring back the action sheet for live people.

**Why:** Profiles are read-only today; the parent design's slice 3 is about doing things from the phone.

**Context:** Live profiles hide the action sheet (`LiveProfile` in `apps/vrcpulse/src/views/user_detail.rs`). The mock action sheet matches on English label text; fix that first (see "Stable ids for sheet actions" below) so translated labels can't break handlers.

**Effort:** M
**Priority:** P2
**Depends on:** Stable ids for sheet actions.

### Alerts ("Alice just came online")

**What:** User-selectable alerts per friend, group or event type, delivered as Android notifications.

**Why:** Parent design slice 4; the reason to carry the app at all when you're not looking at it.

**Context:** Needs live updates (above) and the Android foreground service (parent design T11). World names in notifications need a world cache outside the UI; the eng review noted moving the world cache into the engine at this point (Section 1, design-twice).

**Effort:** L
**Priority:** P2
**Depends on:** Live updates over VRChat's WebSocket.

### Offline friends with last seen, and favorites

**What:** Show the full friend list (`offline=true` pages) with "last seen", and pin favorite groups at the top.

**Why:** Only online friends are fetched today; offline rows exist in the demo only.

**Context:** `LivePlace::Offline { last_seen }` and the Offline section already exist (demo). `LivePerson.favorite` is always false for live rows until favorites are fetched.

**Effort:** M
**Priority:** P3
**Depends on:** None.

## Views

### Stable ids for sheet actions, moderation filters, instance picker

**What:** `SheetAction` carries an id or enum; `on_action` handlers, moderation filters and the editors' group check match ids, not displayed text.

**Why:** Several handlers match English label text (`user_detail.rs` `on_action`, `moderation.rs`, `editors.rs`); translating those labels would silently break them.

**Context:** Carried from the i18n eng review (task T4, 2026-11-29) and again in the friend-info review (T11). Files: `views/user_detail.rs`, `groups.rs`, `avatars.rs`, `moderation.rs`, `components/editors.rs`, `components/sheet.rs`.

**Effort:** S
**Priority:** P1
**Depends on:** None.

### Toasts via tr! at creation; TabStrip takes Vec<String>

**What:** Translate toasts when they are created and let `TabStrip` take owned strings so tab labels can be translated.

**Why:** Remaining English on mock screens (profile tabs, toasts) once those screens go live.

**Context:** Carried from the i18n eng review (T6) and the friend-info review (T12). Files: `components/tab_strip.rs`, `views/me.rs`, `edit_profile.rs`, `login.rs`.

**Effort:** S
**Priority:** P2
**Depends on:** None.

## Locales

### Check VRChat's Korean and Japanese terms for access, trust and status

**What:** Compare the ko/ja values of `access-*`, `trust-*` and `status-*` keys with what VRChat's own Korean and Japanese clients show, and adjust.

**Why:** These keys currently keep VRChat's English names (access types, trust ranks, Join Me / Ask Me) as a best guess; they should match what players see in VRChat.

**Context:** Owner check needed (carried as T10 from the friend-info review). Files: `apps/vrcpulse/locales/ko.ftl`, `ja.ftl`.

**Effort:** S
**Priority:** P2
**Depends on:** None.

## Infrastructure

### Re-check Android session storage before upgrading Dioxus past 0.7.x

**What:** Before bumping `dioxus` past `=0.7.10`, confirm `ndk_context` is still initialized on Android, then re-run the relaunch-stays-signed-in phone check.

**Why:** `AndroidKeystoreStore` reaches the JavaVM through `ndk_context::android_context()`. On 0.7.10, tao 0.34.8 initializes it (`tao-0.34.8/src/platform_impl/android/ndk_glue.rs:220`). Tao 0.35, used by Dioxus 0.8, drops that call, and Dioxus 0.8 initializes it itself. A careless upgrade could silently break saved logins or crash on first Keystore use.

**Context:** Found in the eng review of `docs/designs/friend-info-and-persistent-login.md` (correction C1, decision D10, 2026-11-30). Where to start: grep the new tao/dioxus-desktop sources for `initialize_android_context`; if neither calls it, add a one-time init guarded against re-entry (it asserts when called twice). Check: sign in, force-stop, relaunch, and confirm the app opens on Friends.

**Effort:** S
**Priority:** P3
**Depends on:** Persistent login (Part 1 of the friend-info design) landed.

### iOS Keychain store for the session

**What:** A Keychain-backed `SecureStore` (`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`) so iOS stays signed in across restarts like Android now does.

**Why:** iOS still uses `MemoryStore`, so the session ends when the app closes.

**Context:** `platform_store()` in `apps/vrcpulse/src/auth/secure_store.rs` falls back to `MemoryStore` for iOS. Parent design task T16.

**Effort:** M
**Priority:** P3
**Depends on:** An iOS build of the app.

## Completed

### Android session survives restarts
**Completed:** fded31b (2026-11-30)

### Friend pictures, world names and live profiles
**Completed:** 2f752eb (2026-11-30)
