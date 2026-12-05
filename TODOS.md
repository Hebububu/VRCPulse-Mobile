# TODOS

The implementation plan, in build order: do each step after the steps it depends
on. Scope is parity with VRCX-0's friends list and user dialog (gap
analysis in /office-hours, 2026-12-02), excluding desktop-only features (game-log
stats, launching VRChat, previous instances from the game log, window chrome). Ideas
that aren't planned yet live in `IDEAS.md`.

Reviewed in /plan-eng-review (2026-12-02); decisions D2-D15 are cited where they
changed a step. Step numbers are stable ids and are never reused.

**Rule: finished steps are deleted from this file, not kept or moved to a "Completed"
section.** The commit history is the record. A "Depends on" number with no step is
already done.

VRCX-0 paths are relative to `/home/hebu/VRCX-0` (`src/` frontend,
`crates/` Rust). Design docs cited as `docs/designs/*.md` are local-only: `docs/` is
gitignored and not in the repo.

## Architecture rules (apply to every step)

- **The engine owns social state (D2).** The engine owns the roster, presence and lookup caches (`vrc_engine::social`), settings (`vrc_engine::settings`) and every database write. Pure logic (types, reducers, grouping, sorting, caches) goes in `crates/vrc-social`, which builds for wasm32 so the web preview runs the same code; I/O, the runtime and the database stay in `vrc-engine`, which doesn't build for wasm32. The Dioxus app keeps one thin mirror store that subscribes to engine updates; it never holds its own copy of friend data. The Android service (step 28) is just another host of the same engine.
- **Engine updates reach the UI at most every ~250 ms (D11).** Changes are coalesced so a busy evening doesn't redraw the Friends tab on every event.
- **Actions are confirmed-only (D9) and bound to their account (D12).** One shared action runner: the button shows progress and blocks double taps; state changes only from VRChat's reply; failures show a translated toast with retry. A write job records the account that started it, and every send and retry aborts if the session changed.
- **One rate-limit cooldown per account (D15).** `Retry-After` becomes a shared "not before" time in the client. Background and bulk work wait for it; taps fail fast with "try again in N s".
- **History is honest about gaps (D14).** The engine records when the WebSocket was connected (observation windows). Timers, heatmaps, the friend log and alerts count only observed time; anything earlier is "unknown".

## Phase 0: Foundations

### 3. Local app database and settings

**Status:** In progress. Done: `vrc-engine::settings` (SQLite, schema version 1, one writer thread) stores language and theme on native builds and imports the old WebView `localStorage` value once without overwriting a newer choice; the web preview keeps `localStorage` (`apps/vrcpulse/src/preferences.rs`). Left: turn the settings-only store into the one app database (see Context), then per-account tables for memos, local favorite groups, friend log, feed, online/offline history, observation windows and cached groups, friends and avatars.

**What:** One SQLite file in the engine for everything VRCPulse keeps itself: settings, memos, local favorite groups, the friend log, per-friend feed, online/offline history, observation windows, and cached groups, friends and avatars. Data is scoped per signed-in account. All app settings live here (D5): on first launch, copy language and theme over from webview `localStorage` once; the web preview keeps `localStorage` behind the same settings interface.

**Why:** Steps 15, 17, 25-30 need persistent local data, and the Android service (step 28) reads settings (language for notification text, alert rules) and writes history with no UI running.

**Context:**
- One file, one writer. Today `SettingsStore` owns the file (`settings.sqlite3`, `apps/vrcpulse/src/preferences.rs:87`), its writer thread and the schema chain (`crates/vrc-engine/src/settings.rs:47`, `:94`), all for settings only. Don't open the same file from a second store: two writers and two migration chains would race on `user_version`. Instead, generalize it into one engine `Database` (one connection, one writer thread, one migration chain) with settings as one of its tables. Rename the file (e.g. `vrcpulse.sqlite3`) and adopt an existing `settings.sqlite3` once, or keep the old name.
- One `user_version` for the whole file: each feature that adds tables adds the next migration (v1 → v2 → ...), with a test per step from every older version.
- Per-account data uses an `account_id` column in each table, not separate files. Clear an account's data on sign-out only if the user asks.
- `vrc-social` has no I/O, so the `Social` service records through a port trait defined in `vrc-social` (a `Recorder`, like `Source`): the engine implements it by sending commands to the `Database` writer; the web preview passes an in-memory or no-op one. Stored data the service needs (memos, local favorites, friend log) loads through the same port when the account is set.
- Feed and presence history write on every event: batch them into transactions on the writer thread and use WAL mode.
- The Android service (step 28) uses the same writer when it runs in the same process; separate processes need the cross-process `engine.lock` (T12).
- DB calls run off the async runtime (blocking thread). VRCX-0 equivalent: `crates/persistence`.

**Effort:** M
**Depends on:** None.

### 4. Write requests, action runner and rate-limit cooldown

**Status:** In progress. Done in `vrc-client`: every request is bound to the session generation it started in and fails with `SessionChanged` if the session changes during a send or a 429 wait; `Retry-After` sets a shared per-session cooldown; a request waits at most 5 s and otherwise returns `RetryAfter(n)` (shown as "try again in n seconds"), including after the retry budget is spent. `Request::delete` exists. Left: request builders for the Phase 3-4 writes (only the sign-in POSTs exist), the shared action runner (D9), and the D15 split: today every request waits up to 5 s, but background and bulk work should wait out the cooldown while taps fail fast.

**What:** Request builders in `vrc-protocol` for every POST/PUT/DELETE used in Phases 3-4 (with request-shape tests like `friends.rs` `request_shape`); the shared action runner (D9) that binds each write to its account (D12) and decides, per job, whether to wait out the `Retry-After` cooldown or fail fast (D15).

**Why:** Every action in Phase 3 and every bulk job in step 32 goes through these.

**Context:** Transport tests live in `crates/vrc-client/tests/auth_http.rs` (session change during a 429 wait, shared cooldown across routes, deadline kept after retries). The action runner adds button progress, double-tap blocking and translated error toasts on top.

**Effort:** M
**Depends on:** None.

### 5. Check VRChat's Korean and Japanese terms for access, trust and status

**What:** Compare the ko/ja values of `access-*`, `trust-*` and `status-*` keys with what VRChat's own Korean and Japanese clients show, and adjust.

**Why:** These keys keep VRChat's English names as a best guess; the new badges and sort labels reuse them.

**Context:** Owner check needed (T10 from the friend-info review). Files: `apps/vrcpulse/locales/ko.ftl`, `ja.ftl`.

**Effort:** S
**Depends on:** None.

## Phase 1: The full friend list

### 7. Offline friends and favorites

**Status:** In progress. Done: refresh reads online then offline pages (`AuthSession::friends_roster`); the online list shows as soon as it arrives; an offline failure keeps the cached offline friends and shows a notice; paging ends on the raw page length so a malformed row can't hide later pages; offline rows say "last activity" / "last login"; the Offline section is collapsed by default, pages 50 rows at a time and keeps its state while searching. Left: the friend-id check against `GET auth/user` (D6), favorites and favorite groups, the Favorites section, and a test that converts the same wire value from both pages (`LivePerson::from_friend` with `offline` false and true).

**What:** Fetch the whole roster (`offline=true` pages too) and show the Offline section with last login / last activity. Fetch VRChat favorites and favorite groups; add a Favorites section, optionally split into one sub-header per group, with a choice of which groups feed it and in what order.

**Why:** Favorites aren't fetched: `LivePerson.favorite` is always false for live rows, so the row's star never shows.

**Context:**
- Roster completeness (D6): first confirm with one live `GET auth/user` that your account lists every friend id. Then page online and offline friends, compare with that list, and fetch missing ids one by one. Show "incomplete" only if ids remain unfetched. If the field doesn't exist, fall back to larger per-list page caps. Today's cap is 20 × 100 per list (`crates/vrc-engine/src/friends.rs:11`).
- Done: paging ends on the raw page length, not decoded rows, though `parse_friends_page` drops malformed rows (`crates/vrc-protocol/src/friends.rs:97`, `crates/vrc-engine/src/friends.rs:71`; test `a_malformed_friend_does_not_end_pagination`).
- Presence conversion takes the page source. `offline` from the online page means website (`LivePlace::from_location` in `crates/vrc-social/src/model.rs`); from the offline page it means offline (`LivePerson::from_friend`). Still missing: a test of the same wire value from both pages.
- Favorite memberships are stored apart from the profile. Loading a profile must not reset `favorite` (`LivePerson::from_user` in `crates/vrc-social/src/model.rs` sets it false; `apply_user` in `crates/vrc-social/src/roster.rs` must keep the old value).
- Offline section: collapsed by default, rendered 50 rows at a time with "Show more" (D11).
- VRCX-0: `src/components/sidebar/FriendsSidebar.tsx:492,566,589`, `side-panel/SidePanelSettingsPopover.tsx:353-411`, `side-panel/SidePanelFavoriteGroupOrderDialog.tsx`.
- APIs: `GET auth/user/friends?offline=true`, `GET favorites?type=friend`, `GET favorite/groups`.

**Effort:** M
**Depends on:** 3, 4, 6.

### 8. Sorting, collapsible sections and list settings

**What:** Up to three sort keys (status, name, private last, last active, time in instance, location); collapsible sections whose state is remembered; same-instance options (group on/off, hide grouped friends from other sections, same-instance above favorites).

**Why:** With the full roster the list is too long to scan in API order.

**Context:** VRCX-0: `src/shared/utils/friend.ts:43-85`, `side-panel/SidePanelSettingsPopover.tsx:214-343`, `friends-sidebar/useFriendsSidebarPreferences.ts`. "Last seen" sort is desktop-only (game log) and excluded. "Time in instance" sorts by the realtime source from step 11; until then, hide that option. Sorting is pure code next to the grouping (`crates/vrc-social/src/grouping.rs`), with table tests. Settings go in the step 3 settings table.

**Effort:** M
**Depends on:** 7.

### 9. Richer rows, instance headers and live world/group pages

**What:** Rows: name coloured by trust rank (optional custom colours or per-user random colours), traveling destination, region badge, instance name, closed / strict / age-gated locks, optional avatar frame and nameplate. Instance headers: player count and capacity, owning group. Tapping a location opens the world or group.

**Why:** These are what make the list answer "where is everyone and can I get in" at a glance.

**Context:** Instance lookups (`GET instances/{location}`) go through a `vrc_social::LookupCache` with a short `max_age`; the fetcher limits concurrency, as `MAX_WORLD_LOOKUPS` does for worlds. World and group pages are mock-only today (`views/worlds.rs:51`, `views/groups.rs:126`), so this step adds minimal live world and group pages (name, image, description, and for groups, members) so the taps don't land on "not found". VRCX-0: `friends-sidebar/FriendsSidebarLocation.tsx:148-384`, `FriendsSidebarFriendRow.tsx:62-285`, `FriendsSidebarHeaders.tsx:41`, `useFriendsSidebarDisplayPreferences.ts`.

**Effort:** L
**Depends on:** 6, 7.

## Phase 2: Live presence

### 10. Live updates over VRChat's WebSocket

**What:** Keep the Friends tab and open profiles current without the refresh button: connect to VRChat's pipeline and apply `friend-add`, `friend-delete`, `friend-online`, `friend-offline`, `friend-active`, `friend-location`, `friend-update`, plus `user-update` and `user-location` for yourself. Include the 170-second "pending offline" grace period, a short "recently online" highlight, and a profile refetch when an event signals a profile change.

**Why:** Live presence is the core of a companion app and the base for timers, the friend log, the feed, activity and alerts.

**Context:**
- Snapshot vs event order (D3): each friend keeps the time of their last live event. A REST snapshot never overwrites a friend whose event arrived after the snapshot started. Table tests cover an event before, during and after a snapshot.
- Record observation windows (connected from / to) in the step 3 database (D14).
- Pieces: pipeline token (`VrcClient::pipeline_token` exists), a WebSocket client with the honest User-Agent and the same TLS roots as `reqwest`, event parsing with an `Unknown` arm in `vrc-protocol` (fixture tests per event), reconnect with backoff, and a full friends refetch after every reconnect.
- The event reducer is pure code in `crates/vrc-social`, applied through the `Social` service (D2); the WebSocket client, reconnect and observation-window writes live in `vrc-engine`.
- VRCX-0: `crates/application-realtime/src/realtime/event_kind.rs:44-63`, `friends/runtime/apply.rs:74`, `runtime_types.rs:12`, `friends/presence/reduce.rs:8`, `src/domain/friends/presence.ts`.

**Effort:** L
**Depends on:** 3, 7.

### 11. Your own row, "online for" and time in instance

**What:** Pin yourself at the top of your instance group; show "online for X" on profiles and a time-in-instance timer on rows in same-instance groups; enable the "time in instance" sort.

**Why:** Shows who just arrived and how long a group has been together.

**Context:** Timer source is the realtime online-since / location-since time from step 10, counted only inside observation windows (D14). If someone was already online when the app connected, the start is unknown, so show "online for 2h+" rather than an exact time. Use one shared clock tick for all timers, not one per row. VRCX-0: `src/state/friendLocationTimeStore.ts`, `src/components/friends/FriendInstanceTimer.tsx`, `friendsSidebarVirtualRowBuilder.ts:279`.

**Effort:** S
**Depends on:** 8, 10.

## Phase 3: Doing things from a profile

### 12. Relationship and moderation state; one profile page

**What:** Fetch your player and avatar moderations and friend status; show relationship badges on profiles (friend, request received or sent, blocked, muted, avatar hidden, interaction off, chatbox off) and pick the right buttons (Invite vs Accept vs Send friend request). Retire the mock `UserPage` (D7).

**Why:** Every action in steps 13-18 needs the current state to show the right toggle, and every feature needs one profile page to land on.

**Context:** APIs: `GET auth/user/playermoderations`, `GET auth/user/avatarmoderations`, `GET user/{id}/friendStatus`. VRCX-0: `src/components/dialogs/user-dialog/components/UserRelationshipBadges.tsx:28-63`. Retiring the mock page:
- Delete `UserPage` (`views/user_detail.rs:47`) and the routing split at `:25-37`.
- The web demo maps mock users into the live view model, as `from_mock` does for the Friends tab (`live_friends.rs:18`).
- Search, inbox, groups and favorites still pass mock user ids. Point them at live ids, or keep them demo-only until their screens go live.
- Mock tabs and sheets move over as each later step makes them live.

**Effort:** M
**Depends on:** 1, 4, 6.

### 13. Friend requests and unfriend

**What:** Send, cancel, accept and decline friend requests; unfriend with confirmation.

**Context:** APIs: `POST user/{id}/friendRequest`, `DELETE user/{id}/friendRequest`, `PUT auth/user/notifications/{id}/accept`, `DELETE auth/user/friends/{id}`. Accept and decline need the notification id, not the user id, and the inbox is mock today (`views/inbox.rs:11`). So this step adds a live lookup of pending friend-request notifications by sender, and confirms the decline endpoint (hide/delete notification) with one live call. VRCX-0: `user-dialog/useUserDialogActions.ts:194,312-432`. Mock `ConfirmSheet` exists.

**Effort:** M
**Depends on:** 12.

### 14. Invites, request invite, boop, self-invite

**What:** Invite to your instance and request an invite, each optionally with a saved message (and photo for VRC+); boop with an emoji picker; self-invite to a friend's instance. Same actions from a long-press on Friends rows.

**Context:** APIs: `POST invite/{id}` (`/photo`), `POST requestInvite/{id}` (`/photo`), `GET message/{me}/{type}`, `POST users/{id}/boop`, `POST invite/myself/to/{world}:{instance}`. "Invite to my instance" needs your location from `user-location` (step 10); disable it when you're not in an instance. Photo invites need a non-JSON body: requests are JSON-only today (`request.rs:19`, `client.rs:285`). So add a multipart/image body path and an Android image picker, and verify one photo invite end to end. VRCX-0: `user-dialog/useUserInviteActions.ts:220-304`, `src/components/dialogs/BoopEmojiDialog.tsx`, `friends-sidebar/FriendsSidebarActionItems.tsx:256-302`. Mock `InviteSheet` exists.

**Effort:** L
**Depends on:** 10, 12.

### 15. Favorites from a profile, and local favorite groups

**What:** Add a friend to or remove them from a VRChat favorite group, or an app-only local group, from the profile.

**Context:** APIs: `POST favorites`, `DELETE favorites/{id}`. Local groups in the step 3 database and shown in the step 7 Favorites section. VRCX-0: `src/components/favorites/FavoriteActionMenu.tsx`, `sidebar/useFriendsSidebarFavoriteState.ts`.

**Effort:** S
**Depends on:** 3, 7, 12.

### 16. Moderation and report

**What:** Block, mute, hide/show/reset avatar, avatar interaction on/off, chatbox on/off; report a user with VRChat's categories and reasons.

**Context:** APIs: `POST auth/user/playermoderations`, `PUT auth/user/unplayermoderate`, avatar moderations, `POST moderationReports`; report options from VRChat's remote config. VRCX-0: `user-dialog/useUserModerationActions.ts:82-254`, `components/UserReportDialog.tsx:75`, `userReportOptions.ts`.

**Effort:** M
**Depends on:** 12.

### 17. Notes, memos and search scopes

**What:** Edit the VRChat note (synced) and a local memo per user; search the Friends list by name, username, note, memo or bio.

**Context:** APIs: `POST userNotes`; memo in the step 3 database. VRCX-0: `user-dialog/useUserDialogMemoState.ts:121`, `components/UserNoteMemoDialog.tsx`, `src/features/friends/friendListRows.ts:60`. Mock `NoteMemoSheet` exists. Search filter in `group_people` (`crates/vrc-social/src/grouping.rs`).

**Effort:** S
**Depends on:** 3, 12.

### 18. Group invite and group moderation

**What:** Invite a user to one of your groups; kick or ban them from groups you manage.

**Context:** APIs: `POST groups/{gid}/invites`, `DELETE groups/{gid}/members/{uid}`, `POST groups/{gid}/bans`. Needs your groups and permissions (`GET users/{me}/groups`). Kick and ban ask for confirmation. VRCX-0: `components/UserDialogGroupInviteDialog.tsx:98`, `useUserDialogGroupModeration.ts:190-239`.

**Effort:** M
**Depends on:** 12.

## Phase 4: The complete profile

### 19. Profile header

**What:** Language badges; age-verified, VRC+, trust, nuisance, moderator, developer and economy-creator badges; badge images; profile picture and banner full-size; decorations (avatar frame, nameplate, background); copy ID, name and URL; share; refresh profile; raw JSON view.

**Context:** All from `GET users/{id}` and `GET profile/{id}` tags and fields. VRCX-0: `user-dialog/components/UserDialogHeaderBadges.tsx:94-300`, `UserDialogHeaderSection.tsx:441-1031`, `useUserDialogProfileDecorations.ts`. The engine's profile type grows to hold these; a profile response only updates profile-owned fields (never presence or favorites).

**Effort:** M
**Depends on:** 2, 12.

### 20. Instance panel

**What:** On the Info tab: world thumbnail and name, instance type, player count and capacity, owner or group, friends in that instance, refresh.

**Context:** Instance data from the `vrc_social::LookupCache` added in step 9. Refresh forces a new lookup even when a good entry is cached (`Refetch { force: true }`). VRCX-0: `user-dialog/useUserDialogLocationPanel.ts`, `userDialogLocationUsers.ts:59`, `userDialogLocationOwner.ts`. The game-log player roster and "previous instances" are desktop-only and excluded.

**Effort:** M
**Depends on:** 9, 10, 12.

### 21. Profile details

**What:** Current avatar and its author (with "show avatar author" and "show fallback avatar"), avatar cloning, represented group, home world.

**Context:** APIs: `GET file/{id}` from the avatar image URL, then `GET avatars/{id}`; `GET users/{id}/groups/represented`; home world through the `LookupCache`. VRCX-0: `user-dialog/userDialogCurrentAvatar.ts:140-176`, `components/UserDialogInfoTab.tsx:632-730`.

**Effort:** M
**Depends on:** 6, 12.

### 22. Groups, Worlds and Favorite worlds tabs

**What:** Groups (own, mutual, other; representing marker; member count; search; sort). Worlds the user uploaded (sort by name, updated, created, favorites, popularity; search). The user's public favorite world groups.

**Context:** APIs: `GET users/{id}/groups`, `GET worlds?userId=&releaseStatus=public`, `GET favorite/groups?ownerId=`, `GET worlds/favorites?ownerId=&tag=`. VRCX-0: `user-dialog/userDialogTabService.ts:220-311`, `userDialogListOptions.ts`. Mock tabs to move over: `views/user_detail.rs:231-288`.

**Effort:** M
**Depends on:** 2, 12.

### 23. Mutual friends tab

**What:** Mutual friends list with search and sort (name, last active, friend order); hidden when the user opted out; mutual count on the profile.

**Context:** APIs: `GET users/{id}/mutuals/friends`, `GET users/{id}/mutuals`. VRCX-0: `user-dialog/userDialogTabService.ts:207`, `components/UserDialogDataTabs.tsx`. The ego-graph view is in step 32.

**Effort:** S
**Depends on:** 2, 12.

### 24. Avatars tab

**What:** Your own avatars (and licensed avatars) on your profile; other users' public avatars through an opt-in, user-configured avatar search provider.

**Context:** Own: `GET avatars?user=me`. Others: VRChat has no endpoint, so VRCX-0 queries a third-party provider (`user-dialog/userDialogTabService.ts:240-275`). Off by default. The provider gets a separate HTTP client with no cookies, because the VRChat client attaches and absorbs session cookies on every request (`client.rs:215-217`, `:291`). A test checks that provider requests carry only the user id, with no `Cookie` or `Authorization` header. Filters: all, public, private, licensed; sort by name, update, upload.

**Effort:** M
**Depends on:** 2, 12.

## Phase 5: Memory

### 25. Friend log

**What:** Record friend added, removed, display-name and trust-rank changes, and friend requests you send or cancel. Show Friend No., "friended on" date, past display names and relationship history on profiles, and a Friend Log screen with filters.

**Context:**
- Built only from the WebSocket and API, never the game log.
- First launch seeds the roster silently (D14): no "added" entries, and Friend No. and friended dates show "unknown" for friends who existed before VRCPulse.
- On every later launch, diff the roster against the stored baseline and confirm removals with `GET user/{id}/friendStatus`. Changes found this way are marked as "while VRCPulse was closed", with no exact time.
- VRCX-0: `crates/core/src/friend_log.rs:36-93`, `crates/application-realtime/src/social_baseline/service/friends/baseline.rs:44-95`, `src/features/friends/FriendLogPage.tsx`.

**Effort:** M
**Depends on:** 3, 10.

### 26. Per-friend feed

**What:** A feed tab per friend: location changes, online/offline, status, avatar and bio changes.

**Context:** Recorded from WebSocket events into the step 3 database, inside observation windows (D14). VRCX-0: `user-dialog/components/UserDialogFeedTab.tsx`, `crates/application-realtime/.../friend_avatar_change.rs`.

**Effort:** M
**Depends on:** 3, 10.

### 27. Spike: Android foreground service in the dx build

**What:** A throwaway proof before step 28 (D4, D13). It must show:
- a JNI-backed foreground service added to the dx-generated Gradle project by a post-build patch (like the icon patch);
- `POST_NOTIFICATIONS` granted;
- the chosen service type: `specialUse`, or `dataSync` with its 6-hour daily limit on Android 15;
- that it passes the restart test: after `adb shell am kill`, the service restarts with no Activity, restores the session from the Keystore on its own, and the UI later attaches to the same single WebSocket and single DB writer.

**Why:** Steps 28-30 depend on it. dx can't add a Service itself (`scripts/build-android.ps1:2`), and session restore is UI-driven today (`apps/vrcpulse/src/auth/mod.rs:154`).

**Context:** `ndk_context` must be initialized in the service path too (see "When triggered" below). The result picks the service type and the build patch for step 28.

**Effort:** M
**Depends on:** 6, 10.

### 28. Android foreground service for the realtime connection

**What:** Keep the WebSocket and recording running while the app is in the background, with a visible notification the user can turn off.

**Why:** Without it the friend log, feed and activity only record while the screen is open, and alerts can't fire.

**Context:** Parent design T11. Uses the service type, build patch and restart handling proven in step 27. The service hosts the same engine (D2); nothing moves. Watch battery: reconnect backoff and a setting to stop collecting.

**Effort:** L
**Depends on:** 25, 26, 27.

### 29. Activity tab

**What:** Weekday x hour heatmap of when a friend is online over 30 days, 90 days or all, with the busiest day and hour.

**Context:** From recorded `friend-online`/`friend-offline` events, counting only time inside observation windows (D14); unobserved hours are excluded, not counted as offline. Mock UI exists (`ActivityTab`, `views/user_detail.rs:411`, `components::Heatmap`); keep its "gaps aren't counted" hint. VRCX-0: `user-dialog/useUserActivityPanelController.ts`, `crates/persistence/src/activity/repository.rs`. VRCX's overlap view uses your game-log history (desktop-only); see `IDEAS.md`.

**Effort:** M
**Depends on:** 28.

### 30. Alerts ("Alice just came online")

**What:** User-selectable alerts per friend, favorite group or event type, delivered as Android notifications.

**Context:** Parent design slice 4. Notification text uses the language from the step 3 settings table. Never alert on state that already existed when the app connected or reconnected (D14); only on changes seen live.

**Effort:** L
**Depends on:** 28.

## Phase 6: Friends extras

### 31. Your status from the Friends tab

**What:** On your own row: set status (join me, online, ask me, busy), edit or clear the status description, recent status history (last 10), status presets.

**Context:** API: `PUT users/{id}`. VRCX-0: `friends-sidebar/FriendsSidebarActionItems.tsx:124-203`. Shares code with the Me tab's quick status (`views/me.rs`).

**Effort:** S
**Depends on:** 11.

### 32. Worlds view, custom tabs and bulk tools

**What:**
- Worlds view: friends grouped by world, then instance, with counts.
- Custom tabs: one tab per chosen set of favorite groups; world-room tabs grouping friends by favorite worlds.
- Mutual-friends ego graph.
- Bulk tools: load all friend profiles (with progress), load mutual counts for everyone, multi-select unfriend with confirmation.

**Context:** VRCX-0: `src/features/friends/FriendsLocationsPage.tsx`, `friendsLocationsWorlds.ts`, `sidebar/friends-sidebar/favoriteCollectionSidebarRows.ts`, `sidebar/world-rooms/WorldRoomsSidebar.tsx`, `user-dialog/components/UserDialogMutualGraph.tsx`, `services/friendProfileLoadService.ts:109`, `features/friends/useFriendListRowActions.ts:347,496`. Bulk jobs run sequentially through the step 4 action runner and shared cooldown, bound to their account.

**Effort:** L
**Depends on:** 8, 13, 23.

### 33. Account switcher

**What:** Stay signed in to several VRChat accounts and switch between them from your own row or the Me tab.

**Context:** `SecureStore` holds one session today (`apps/vrcpulse/src/auth/secure_store.rs`). Friend state and lookup caches are scoped by account (`Social::set_account`), and requests are bound to their session (step 4). The database isn't yet: step 3's per-account tables are still to come. VRCX-0: `friends-sidebar/AccountSwitcherPopover.tsx`.

**Effort:** M
**Depends on:** 3, 4, 6.

## When triggered

### Re-check Android session storage before upgrading Dioxus past 0.7.x

**What:** Before bumping `dioxus` past `=0.7.10`, confirm `ndk_context` is still initialized on Android, then re-run the relaunch-stays-signed-in phone check.

**Why:** `AndroidKeystoreStore` reaches the JavaVM through `ndk_context::android_context()`. On 0.7.10, tao 0.34.8 initializes it (`tao-0.34.8/src/platform_impl/android/ndk_glue.rs:220`). Tao 0.35, used by Dioxus 0.8, drops that call, and Dioxus 0.8 initializes it itself. A careless upgrade could silently break saved logins or crash on first Keystore use.

**Context:** Found in the eng review of `docs/designs/friend-info-and-persistent-login.md` (local-only; correction C1, decision D10, 2026-11-30). Grep the new tao/dioxus-desktop sources for `initialize_android_context`; if neither calls it, add a one-time init guarded against re-entry (it asserts when called twice). Check: sign in, force-stop, relaunch, and confirm the app opens on Friends. Also re-run the step 27 restart test.

**Effort:** S
**Depends on:** A Dioxus upgrade.

### Align the dx CLI with the pinned Dioxus version

**What:** Install the `dx` CLI that matches `dioxus = "=0.7.10"` (`cargo install dioxus-cli --version 0.7.10 --locked`), or bump both together.

**Why:** With dx 0.7.11 installed, `dx serve` reports "dx and dioxus versions are incompatible". The web preview still built (QA, 2026-12-02), but Android builds and asset bundling depend on matching versions.

**Context:** The pin and its reason are in `apps/vrcpulse/Cargo.toml`. If bumping instead, follow the Dioxus re-check above.

**Effort:** S
**Depends on:** The next Android build.
