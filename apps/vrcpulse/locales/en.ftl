# VRCPulse English. Every key here must exist in ko.ftl and ja.ftl (checked by tests).
# Never put a word that changes with the previous sound directly after a { $variable }
# in ko.ftl (이/가, 을/를, 은/는): reword instead.

## common
common-on = On
common-off = Off

## theme
theme-system = System
theme-light = Light
theme-dark = Dark

## settings
settings-back = Me
settings-title = Settings
settings-appearance = Appearance
settings-language = Language
settings-alerts = Alerts
settings-alert-rules = Alert rules
settings-alert-rules-sub = Who and what you get alerts for
settings-data-privacy = Data and privacy
settings-record-activity = Record friend activity
settings-record-activity-hint = Builds Feed and the Activity tab. Stays on this phone.
settings-keep-memos = Keep memos on this phone
settings-clear-history = Clear local history
settings-avatar-provider = Avatar search provider
settings-avatar-provider-hint = VRChat has no avatar search. Add a provider URL to search avatars.
settings-account = Account
settings-signed-in-as = Signed in as
settings-two-factor = Two-factor sign-in
settings-about = About
settings-version = Version
settings-clear-title = Clear local history?
settings-clear-message = Feed history, activity, and memos stored on this phone are deleted. This can't be undone.
settings-clear-confirm = Clear
settings-cleared-toast = Cleared (not connected yet)

## sign out
sign-out = Sign out
sign-out-busy = Signing out…
sign-out-title = Sign out?
sign-out-message-two-factor = You'll need your password and two-factor code to sign in again. Alerts stop until you do.
sign-out-message = You'll need your password to sign in again. Alerts stop until you do.

## errors (English text must match the old AuthError::user_message; see test 7)
error-invalid-credentials = Wrong username or password.
error-code-rejected = That code didn't work. Check it and try again.
error-unsupported-two-factor = Your account only offers a sign-in method VRCPulse doesn't support yet. Turn on an authenticator app or email codes in VRChat.
error-session-expired = Your sign-in timed out. Enter your password again.
error-store-locked = Secure storage is locked. Unlock your device and try again.
error-store-failed = Secure storage on this device isn't working.
error-network = Can't reach VRChat. Check your connection and try again.
error-rate-limited = VRChat is limiting requests. Wait a minute and try again.
error-retry-after = VRChat is limiting requests. Try again in { $n } seconds.
error-session-changed = Request cancelled because the signed-in session changed.
error-server = VRChat returned an error: { $message }
error-server-text = { $text }
error-unexpected = VRChat sent a reply VRCPulse couldn't read. Try again.
error-no-session = VRChat didn't start a session. Try signing in again.
error-client-start = Couldn't start the VRChat client.
error-internal = Something went wrong. Try again.

## notices
notice-not-saved = Signed in, but this device couldn't save the session. You'll need to sign in again next time.

tab-info = Info
friends-offline-count = Offline ({ $n })
friends-show-more = Show more
friends-last-login = Last login: { $when }
friends-last-activity = Last activity: { $when }
friends-offline-load-failed = Couldn't refresh offline friends.
tab-groups = Groups
tab-worlds = Worlds
tab-avatars = Avatars
tab-activity = Activity
tab-days = { $n } days
tab-all = All
tab-instances = Instances
tab-visits = Your visits
tab-users = Users
tab-icon = Icon
tab-banner = Banner
tab-background = Background
tab-blocked = Blocked
tab-muted = Muted
tab-avatar = Avatar
tab-friends = Friends
tab-public = Public
tab-private = Private
tab-gallery = Gallery
tab-overview = Overview
tab-posts = Posts
tab-events = Events
tab-members = Members
tab-photos = Photos
edit-profile-saved-local = Saved on this device. VRChat sync isn't connected yet.
toast-demo-action = { $action } (not connected yet)
toast-demo-preview = This action isn't connected in the preview.
toast-avatar-switched = Switched avatar.
toast-upload-unavailable = Image upload is unavailable.
toast-blocked = Blocked { $name }.
toast-unblocked = Unblocked { $name }.
toast-added-to = Added to { $name }.
toast-removed = Removed { $name }.
toast-moved-to = Moved to { $name }.
toast-moderation-undone = Undid the moderation setting for { $name }.
toast-home-set = Set as home.
toast-home-reset = Home reset.
toast-created = Created { $name }.
toast-invites-sent = Invites sent.
toast-visibility-changed = Visibility changed.
toast-saved = Saved.
toast-tags-saved = Tags saved.
toast-joined = Joined { $name }.
toast-declined = Declined.
toast-request-canceled = Request canceled.
toast-request-sent = Join request sent.
toast-group-shown = Group shown on your profile.
toast-group-hidden = Group hidden from your profile.
toast-group-left = Left { $name }.
toast-group-invites = Invited { $n } to { $name }.
toast-posted = Posted.
toast-event-created = Event created.
toast-accepted-from = Accepted the request from { $name }.
toast-joining = Joining { $name }.
toast-invited = Invited { $name }.
toast-dismissed = Dismissed.
toast-replied = Replied: “{ $message }”
toast-favorite-added = Added { $name } to favorites.
toast-favorite-removed = Removed { $name } from favorites.
toast-booped = Booped { $name }.
toast-avatar-hidden = Avatar hidden.
toast-avatar-shown = Avatar shown.
toast-interaction-disabled = Avatar interaction disabled.
toast-interaction-enabled = Avatar interaction enabled.
toast-chatbox-hidden = Chatbox hidden.
toast-chatbox-shown = Chatbox shown.
toast-muted = Muted { $name }.
toast-unmuted = Unmuted { $name }.
toast-now-friends = You and { $name } are now friends.
toast-friend-request-sent = Sent a friend request to { $name }.
toast-invited-to-group = Invited { $name } to { $group }.
toast-invite-requested = Requested an invite from { $name }.
toast-with-message = { $action } Message: “{ $message }”
toast-unfriended = Unfriended { $name }.
toast-background-saved = Background saved on this device.
profile-demo-avatar-yours = You made this avatar.
profile-demo-memo-saved = Memo saved. Note sync isn't connected yet.
notice-memory-only = Signed in until the app closes. You'll need to sign in again next time.
notice-session-expired = Your session expired. Sign in again.
notice-sign-out-failed = Sign-out didn't finish:

## login
login-tagline = Your VRChat friends, in your pocket.
login-signing-you-in = Signing you in…
login-try-again = Try again
login-username = Username or email
login-password = Password
login-signing-in = Signing in…
login-sign-in = Sign in
login-password-hint = Your password is only used to sign in. VRCPulse keeps the session, never the password.
login-missing-credentials = Enter your VRChat username and password.
login-verifying = Verifying…
login-verify = Verify
login-back = Back
two-factor-prompt-totp = Enter the code from your authenticator app for { $name }
two-factor-prompt-email = Enter the code VRChat sent to the email address on the account
two-factor-prompt-recovery = Enter one of your saved recovery codes for { $name }
two-factor-field-code = Verification code
two-factor-field-recovery = Recovery code
two-factor-switch-totp = Use your authenticator app instead
two-factor-switch-email = Use the code from your email instead
two-factor-switch-recovery = Use a recovery code instead
two-factor-invalid-totp = Enter the 6-digit code from your authenticator app.
two-factor-invalid-email = Enter the 6-digit code from the email.
two-factor-invalid-recovery = Enter an 8-character recovery code.

## friends
friends-load-failed = Couldn't load friends.
friends-retry = Retry
friends-title = Friends
friends-online-count = { $n } online
friends-refresh = Refresh friends
friends-refreshing = Refreshing
friends-search = Search friends
friends-search-vrchat = Search VRChat
friends-loading = Loading friends
friends-truncated = The friend list is incomplete. Showing { $n } friends.
friends-together = { $n } together
friends-section-elsewhere = Private or traveling
friends-section-website = On website
friends-section-offline = Offline
friends-empty = No friends to show.
friends-no-match = No friends match “{ $query }”.
friends-last-seen = Last seen { $when }
friends-favorite = Favorite

## places (access types and trust ranks are VRChat's own names; see docs/designs/i18n.md premise 4)
place-private = Private instance
place-traveling = Traveling…
place-website = On website
place-offline = Offline
access-public = Public
access-friends-plus = Friends+
access-friends = Friends
access-invite-plus = Invite+
access-invite = Invite
access-group-public = Group Public
access-group-plus = Group+
access-group = Group

## status and trust
status-join-me = Join Me
status-online = Online
status-ask-me = Ask Me
status-busy = Do Not Disturb
status-offline = Offline
trust-visitor = Visitor
trust-new = New User
trust-user = User
trust-known = Known User
trust-trusted = Trusted User

## time
time-just-now = just now
time-minutes-ago = { $n } min ago
time-hours-ago = { $n } h ago
time-days-ago = { $n } d ago
time-date = { $date }

## profile
profile-back = Back
profile-loading = Loading profile
profile-not-found = This user wasn't found.
profile-load-failed = Couldn't load this profile.
profile-details-failed = Couldn't load the full profile.
profile-section-profile = Profile
profile-section-bio = Bio
profile-trust = Trust rank
profile-platform = Platform
profile-location = Location
profile-last-login = Last login
profile-last-activity = Last active
profile-joined = Joined
profile-badges = Badges
