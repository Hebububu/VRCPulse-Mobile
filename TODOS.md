# TODOS

The implementation plan, in build order: do step 1 first, then each step after the
steps it depends on. Scope for steps 3-30 is parity with VRCX-0's friends list and user
dialog (gap analysis in /office-hours, 2026-12-02), excluding desktop-only features
(game-log stats, launching VRChat, previous instances from the game log, window
chrome). Ideas that aren't planned yet live in `IDEAS.md`.

VRCX-0 paths below are relative to `/home/hebu/VRCX-0` (`src/` frontend, `crates/` Rust).

## Phase 0: Foundations

### 1. Stable ids for sheet actions, moderation filters, instance picker

**What:** `SheetAction` carries an id or enum; `on_action` handlers, moderation filters and the editors' group check match ids, not displayed text.

**Why:** Several handlers match English label text (`user_detail.rs` `on_action`, `moderation.rs`, `editors.rs`); translating those labels would silently break them. Every live action in Phase 3 goes through these sheets.

**Context:** Carried from the i18n eng review (task T4, 2026-11-29) and again in the friend-info review (T11). Files: `views/user_detail.rs`, `groups.rs`, `avatars.rs`, `moderation.rs`, `components/editors.rs`, `components/sheet.rs`.

**Effort:** S
**Depends on:** None.

### 2. Toasts via tr! at creation; TabStrip takes Vec<String>

**What:** Translate toasts when they are created and let `TabStrip` take owned strings so tab labels can be translated.

**Why:** The profile tabs (Phase 4) and every action toast (Phase 3) go live in three languages.

**Context:** Carried from the i18n eng review (T6) and the friend-info review (T12). Files: `components/tab_strip.rs`, `views/me.rs`, `edit_profile.rs`, `login.rs`.

**Effort:** S
**Depends on:** None.

### 3. Local app database

**What:** A small SQLite store in the engine (not webview `localStorage`) for data VRCPulse keeps itself: memos, local favorite groups, the friend log, per-friend feed and online/offline history, list settings. Scoped per signed-in account.

**Why:** Steps 13, 15, 16, 24-27 all need persistent local data, and the Android foreground service (step 26) must write it without the UI running.

**Context:** Today only language and theme persist, in webview `localStorage` (`i18n.rs`, `theme.rs`). VRCX-0 equivalent: `crates/persistence`. Decide schema versioning and per-account separation up front; clear an account's data on sign-out only if the user asks.

**Effort:** M
**Depends on:** None.

### 4. Write requests and an instance store

**What:** Request builders in `vrc-protocol` for every POST/PUT/DELETE used in Phases 3-4, and an `InstancesStore` (like `WorldsStore`) caching `GET instances/{location}` (player count, capacity, owner or group, closed, age gate, instance name).

**Why:** Actions and instance details need both. The instance cache serves list headers (step 8) and the profile instance panel (step 19).

**Context:** `vrc-protocol/src/request.rs` already has `Method::{Get,Post,Put}`; add `Delete` if missing. Pattern to copy: `apps/vrcpulse/src/worlds_state.rs`. Unknown fields kept in `extra`, as in `user.rs`.

**Effort:** M
**Depends on:** None.

### 5. Check VRChat's Korean and Japanese terms for access, trust and status

**What:** Compare the ko/ja values of `access-*`, `trust-*` and `status-*` keys with what VRChat's own Korean and Japanese clients show, and adjust.

**Why:** These keys keep VRChat's English names as a best guess; the new badges and sort labels reuse them.

**Context:** Owner check needed (T10 from the friend-info review). Files: `apps/vrcpulse/locales/ko.ftl`, `ja.ftl`.

**Effort:** S
**Depends on:** None.

## Phase 1: The full friend list

### 6. Offline friends and favorites

**What:** Fetch the whole roster (`offline=true` pages too) and show the Offline section with last login / last activity. Fetch VRChat favorites and favorite groups; add a Favorites section, optionally split into one sub-header per group, with a choice of which groups feed it and in what order.

**Why:** Only online friends are fetched; `LivePerson.favorite` is always false for live rows.

**Context:** `LivePlace::Offline { last_seen }` and the Offline section exist (demo). VRCX-0: `src/components/sidebar/FriendsSidebar.tsx:492,566,589`, `side-panel/SidePanelSettingsPopover.tsx:353-411`, `side-panel/SidePanelFavoriteGroupOrderDialog.tsx`. APIs: `GET auth/user/friends?offline=true`, `GET favorites?type=friend`, `GET favorite/groups`. Active (website) friends section stays; VRCX collapses it by default.

**Effort:** M
**Depends on:** None.

### 7. Sorting, collapsible sections and list settings

**What:** Up to three sort keys (status, name, private last, last active, time in instance, location); collapsible sections whose state is remembered; same-instance options (group on/off, hide grouped friends from other sections, same-instance above favorites).

**Why:** With the full roster the list is too long to scan in API order.

**Context:** VRCX-0: `src/shared/utils/friend.ts:43-85`, `side-panel/SidePanelSettingsPopover.tsx:214-343`, `friends-sidebar/useFriendsSidebarPreferences.ts`. "Last seen" sort is desktop-only (game log) and excluded. "Time in instance" sorts by the realtime source from step 10; until then, hide that option. Pure sorting goes in `live_friends.rs` next to `group_people`, with tests.

**Effort:** M
**Depends on:** 6.

### 8. Richer rows and instance headers

**What:** Rows: name coloured by trust rank (optional custom colours or per-user random colours), traveling destination, region badge, instance name, closed / strict / age-gated locks, optional avatar frame and nameplate. Instance headers: player count and capacity, owning group. Tapping a location opens the world or group.

**Why:** These are what make the list answer "where is everyone and can I get in" at a glance.

**Context:** VRCX-0: `friends-sidebar/FriendsSidebarLocation.tsx:148-384`, `FriendsSidebarFriendRow.tsx:62-285`, `FriendsSidebarHeaders.tsx:41`, `useFriendsSidebarDisplayPreferences.ts`. Uses `InstancesStore` from step 4.

**Effort:** M
**Depends on:** 4, 6.

## Phase 2: Live presence

### 9. Live updates over VRChat's WebSocket

**What:** Keep the Friends tab and open profiles current without the refresh button: connect to VRChat's pipeline and apply `friend-add`, `friend-delete`, `friend-online`, `friend-offline`, `friend-active`, `friend-location`, `friend-update`, plus `user-update` and `user-location` for yourself. Include the 170-second "pending offline" grace period, a short "recently online" highlight, and a profile refetch when an event signals a profile change.

**Why:** Live presence is the core of a companion app and the base for timers, the friend log, the feed, activity and alerts.

**Context:** Chosen as the next slice in /office-hours (2026-11-30). `PeopleStore` (`apps/vrcpulse/src/people_state.rs`) is keyed by id for this: an event upserts one `LivePerson` and keeps its `detail`. New world ids go through `WorldsStore::request`. Pieces: pipeline token (`VrcClient::pipeline_token` exists), a WebSocket client with the honest User-Agent and `webpki-roots`/platform verifier on mobile, event parsing with an `Unknown` arm in `vrc-protocol`, reconnect with backoff, and a full friends refetch after every reconnect. VRCX-0: `crates/application-realtime/src/realtime/event_kind.rs:44-63`, `friends/runtime/apply.rs:74`, `runtime_types.rs:12`, `src/domain/friends/presence.ts`. Start with /plan-eng-review on a short design.

**Effort:** L
**Depends on:** 6.

### 10. Your own row, "online for" and time in instance

**What:** Pin yourself at the top of your instance group; show "online for X" on profiles and a time-in-instance timer on rows in same-instance groups; enable the "time in instance" sort.

**Why:** Shows who just arrived and how long a group has been together.

**Context:** Timer source is the realtime `onlineSinceMs` / location `sinceMs` from step 9 (VRCX-0's game-log source is desktop-only). VRCX-0: `src/state/friendLocationTimeStore.ts`, `src/components/friends/FriendInstanceTimer.tsx`, `friendsSidebarVirtualRowBuilder.ts:279`.

**Effort:** S
**Depends on:** 7, 9.

## Phase 3: Doing things from a profile

### 11. Relationship and moderation state

**What:** Fetch your player and avatar moderations and friend status; show relationship badges on profiles (friend, request received or sent, blocked, muted, avatar hidden, interaction off, chatbox off) and pick the right buttons (Invite vs Accept vs Send friend request).

**Why:** Every action in steps 12-16 needs the current state to show the right toggle.

**Context:** APIs: `GET auth/user/playermoderations`, `GET auth/user/avatarmoderations`, `GET user/{id}/friendStatus`. VRCX-0: `src/components/dialogs/user-dialog/components/UserRelationshipBadges.tsx:28-63`. The mock `UserPage` (`views/user_detail.rs:48`) already has the `Relation` button layout to reuse; retire the mock page once live profiles cover it.

**Effort:** M
**Depends on:** 1, 4.

### 12. Friend requests and unfriend

**What:** Send, cancel, accept and decline friend requests; unfriend with confirmation.

**Context:** APIs: `POST user/{id}/friendRequest`, `DELETE user/{id}/friendRequest`, `PUT auth/user/notifications/{id}/accept`, `DELETE auth/user/friends/{id}`. VRCX-0: `user-dialog/useUserDialogActions.ts:194,312-432`. Mock `ConfirmSheet` exists.

**Effort:** S
**Depends on:** 11.

### 13. Invites, request invite, boop, self-invite

**What:** Invite to your instance and request an invite, each optionally with a saved message (and photo for VRC+); boop with an emoji picker; self-invite to a friend's instance. Same actions from a long-press on Friends rows.

**Context:** APIs: `POST invite/{id}` (`/photo`), `POST requestInvite/{id}` (`/photo`), `GET message/{me}/{type}`, `POST users/{id}/boop`, `POST invite/myself/to/{world}:{instance}`. "Invite to my instance" needs your location from `user-location` (step 9); disable it when you're not in an instance. VRCX-0: `user-dialog/useUserInviteActions.ts:220-304`, `src/components/dialogs/BoopEmojiDialog.tsx`, `friends-sidebar/FriendsSidebarActionItems.tsx:256-302`. Mock `InviteSheet` exists.

**Effort:** M
**Depends on:** 9, 11.

### 14. Favorites from a profile, and local favorite groups

**What:** Add a friend to or remove them from a VRChat favorite group, or an app-only local group, from the profile.

**Context:** APIs: `POST favorites`, `DELETE favorites/{id}`. Local groups in the step 3 database and shown in the step 6 Favorites section. VRCX-0: `src/components/favorites/FavoriteActionMenu.tsx`, `sidebar/useFriendsSidebarFavoriteState.ts`.

**Effort:** S
**Depends on:** 3, 6, 11.

### 15. Moderation and report

**What:** Block, mute, hide/show/reset avatar, avatar interaction on/off, chatbox on/off; report a user with VRChat's categories and reasons.

**Context:** APIs: `POST auth/user/playermoderations`, `PUT auth/user/unplayermoderate`, avatar moderations, `POST moderationReports`; report options from VRChat's remote config. VRCX-0: `user-dialog/useUserModerationActions.ts:82-254`, `components/UserReportDialog.tsx:75`, `userReportOptions.ts`.

**Effort:** M
**Depends on:** 11.

### 16. Notes, memos and search scopes

**What:** Edit the VRChat note (synced) and a local memo per user; search the Friends list by name, username, note, memo or bio.

**Context:** APIs: `POST userNotes`; memo in the step 3 database. VRCX-0: `user-dialog/useUserDialogMemoState.ts:121`, `components/UserNoteMemoDialog.tsx`, `src/features/friends/friendListRows.ts:60`. Mock `NoteMemoSheet` exists. Search filter in `group_people` (`live_friends.rs:175`).

**Effort:** S
**Depends on:** 3, 11.

### 17. Group invite and group moderation

**What:** Invite a user to one of your groups; kick or ban them from groups you manage.

**Context:** APIs: `POST groups/{gid}/invites`, `DELETE groups/{gid}/members/{uid}`, `POST groups/{gid}/bans`. Needs your groups and permissions (`GET users/{me}/groups`). VRCX-0: `components/UserDialogGroupInviteDialog.tsx:98`, `useUserDialogGroupModeration.ts:190-239`.

**Effort:** M
**Depends on:** 11.

## Phase 4: The complete profile

### 18. Profile header

**What:** Language badges; age-verified, VRC+, trust, nuisance, moderator, developer and economy-creator badges; badge images; profile picture and banner full-size; decorations (avatar frame, nameplate, background); copy ID, name and URL; share; refresh profile; raw JSON view.

**Context:** All from `GET users/{id}` and `GET profile/{id}` tags and fields. VRCX-0: `user-dialog/components/UserDialogHeaderBadges.tsx:94-300`, `UserDialogHeaderSection.tsx:441-1031`, `useUserDialogProfileDecorations.ts`. `FullProfile` (`live_friends.rs:66`) grows to hold these.

**Effort:** M
**Depends on:** 2.

### 19. Instance panel

**What:** On the Info tab: world thumbnail and name, instance type, player count and capacity, owner or group, friends in that instance, refresh.

**Context:** `InstancesStore` (step 4). VRCX-0: `user-dialog/useUserDialogLocationPanel.ts`, `userDialogLocationUsers.ts:59`, `userDialogLocationOwner.ts`. The game-log player roster and "previous instances" are desktop-only and excluded.

**Effort:** M
**Depends on:** 4, 9.

### 20. Profile details

**What:** Current avatar and its author (with "show avatar author" and "show fallback avatar"), avatar cloning, represented group, home world.

**Context:** APIs: `GET file/{id}` from the avatar image URL, then `GET avatars/{id}`; `GET users/{id}/groups/represented`; home world through `WorldsStore`. VRCX-0: `user-dialog/userDialogCurrentAvatar.ts:140-176`, `components/UserDialogInfoTab.tsx:632-730`.

**Effort:** M
**Depends on:** None.

### 21. Groups, Worlds and Favorite worlds tabs

**What:** Groups (own, mutual, other; representing marker; member count; search; sort). Worlds the user uploaded (sort by name, updated, created, favorites, popularity; search). The user's public favorite world groups.

**Context:** APIs: `GET users/{id}/groups`, `GET worlds?userId=&releaseStatus=public`, `GET favorite/groups?ownerId=`, `GET worlds/favorites?ownerId=&tag=`. VRCX-0: `user-dialog/userDialogTabService.ts:220-311`, `userDialogListOptions.ts`. Mock tabs exist in `views/user_detail.rs:228-283`.

**Effort:** M
**Depends on:** 2.

### 22. Mutual friends tab

**What:** Mutual friends list with search and sort (name, last active, friend order); hidden when the user opted out; mutual count on the profile.

**Context:** APIs: `GET users/{id}/mutuals/friends`, `GET users/{id}/mutuals`. VRCX-0: `user-dialog/userDialogTabService.ts:207`, `components/UserDialogDataTabs.tsx`. The ego-graph view is in step 30.

**Effort:** S
**Depends on:** 2.

### 23. Avatars tab

**What:** Your own avatars (and licensed avatars) on your profile; other users' public avatars through an opt-in, user-configured avatar search provider.

**Context:** Own: `GET avatars?user=me`. Others: VRChat has no endpoint, so VRCX-0 queries a third-party provider (`user-dialog/userDialogTabService.ts:240-275`). Off by default; sends the user id to that provider only when enabled. Filters: all, public, private, licensed; sort by name, update, upload.

**Effort:** M
**Depends on:** 2.

## Phase 5: Memory

### 24. Friend log

**What:** Record friend added, removed, display-name and trust-rank changes, and friend requests you send or cancel. Show Friend No., "friended on" date, past display names and relationship history on profiles, and a Friend Log screen with filters.

**Context:** Built only from the websocket and API, never the game log. On every launch, diff the roster against the stored baseline and confirm removals with `GET user/{id}/friendStatus` so adds and removals made while the app was closed are caught (times are then approximate). VRCX-0: `crates/core/src/friend_log.rs:36-93`, `crates/application-realtime/src/social_baseline/service/friends/baseline.rs:44-95`, `src/features/friends/FriendLogPage.tsx`.

**Effort:** M
**Depends on:** 3, 9.

### 25. Per-friend feed

**What:** A feed tab per friend: location changes, online/offline, status, avatar and bio changes.

**Context:** Recorded from websocket events into the step 3 database. VRCX-0: `user-dialog/components/UserDialogFeedTab.tsx`, `crates/application-realtime/.../friend_avatar_change.rs`.

**Effort:** M
**Depends on:** 3, 9.

### 26. Android foreground service for the realtime connection

**What:** Keep the websocket and recording running while the app is in the background, with a visible notification the user can turn off.

**Why:** Without it the friend log, feed and activity only record while the screen is open, and alerts can't fire.

**Context:** Parent design T11. Move the world cache into the engine at this point (eng review Section 1) so recording and notifications don't depend on the UI. Watch battery: reconnect backoff and a setting to stop collecting.

**Effort:** L
**Depends on:** 9, 24, 25.

### 27. Activity tab

**What:** Weekday x hour heatmap of when a friend is online over 30 days, 90 days or all, with the busiest day and hour.

**Context:** From recorded `friend-online`/`friend-offline` events (step 3 table). Mock UI exists (`ActivityTab`, `views/user_detail.rs:410`, `components::Heatmap`); keep its "gaps aren't counted" hint. VRCX-0: `user-dialog/useUserActivityPanelController.ts`, `crates/persistence/src/activity/repository.rs`. VRCX's overlap view uses your game-log history (desktop-only); see `IDEAS.md`.

**Effort:** M
**Depends on:** 26.

### 28. Alerts ("Alice just came online")

**What:** User-selectable alerts per friend, favorite group or event type, delivered as Android notifications.

**Context:** Parent design slice 4. World names in notifications use the engine world cache from step 26.

**Effort:** L
**Depends on:** 26.

## Phase 6: Friends extras

### 29. Your status from the Friends tab

**What:** On your own row: set status (join me, online, ask me, busy), edit or clear the status description, recent status history (last 10), status presets.

**Context:** API: `PUT users/{id}`. VRCX-0: `friends-sidebar/FriendsSidebarActionItems.tsx:124-203`. Shares code with the Me tab's quick status (`views/me.rs`).

**Effort:** S
**Depends on:** 10.

### 30. Worlds view, custom tabs and bulk tools

**What:**
- Worlds view: friends grouped by world, then instance, with counts.
- Custom tabs: one tab per chosen set of favorite groups; world-room tabs grouping friends by favorite worlds.
- Mutual-friends ego graph.
- Bulk tools: load all friend profiles (with progress), load mutual counts for everyone, multi-select unfriend.

**Context:** VRCX-0: `src/features/friends/FriendsLocationsPage.tsx`, `friendsLocationsWorlds.ts`, `sidebar/friends-sidebar/favoriteCollectionSidebarRows.ts`, `sidebar/world-rooms/WorldRoomsSidebar.tsx`, `user-dialog/components/UserDialogMutualGraph.tsx`, `services/friendProfileLoadService.ts:109`, `features/friends/useFriendListRowActions.ts:347,496`. Bulk loads must respect rate limits (sequential, backoff on 429).

**Effort:** L
**Depends on:** 7, 12, 22.

### 31. Account switcher

**What:** Stay signed in to several VRChat accounts and switch between them from your own row or the Me tab.

**Context:** `SecureStore` holds one session today (`apps/vrcpulse/src/auth/secure_store.rs`); stores are already scoped by owner (`PeopleStore::sync_owner`). VRCX-0: `friends-sidebar/AccountSwitcherPopover.tsx`.

**Effort:** M
**Depends on:** 3.

## When triggered

### Re-check Android session storage before upgrading Dioxus past 0.7.x

**What:** Before bumping `dioxus` past `=0.7.10`, confirm `ndk_context` is still initialized on Android, then re-run the relaunch-stays-signed-in phone check.

**Why:** `AndroidKeystoreStore` reaches the JavaVM through `ndk_context::android_context()`. On 0.7.10, tao 0.34.8 initializes it (`tao-0.34.8/src/platform_impl/android/ndk_glue.rs:220`). Tao 0.35, used by Dioxus 0.8, drops that call, and Dioxus 0.8 initializes it itself. A careless upgrade could silently break saved logins or crash on first Keystore use.

**Context:** Found in the eng review of `docs/designs/friend-info-and-persistent-login.md` (correction C1, decision D10, 2026-11-30). Grep the new tao/dioxus-desktop sources for `initialize_android_context`; if neither calls it, add a one-time init guarded against re-entry (it asserts when called twice). Check: sign in, force-stop, relaunch, and confirm the app opens on Friends.

**Effort:** S
**Depends on:** A Dioxus upgrade.

## Completed

### Android session survives restarts
**Completed:** fded31b (2026-11-30)

### Friend pictures, world names and live profiles
**Completed:** 2f752eb (2026-11-30)
