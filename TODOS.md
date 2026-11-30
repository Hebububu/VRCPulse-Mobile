# TODOS

## Infrastructure

### Re-check Android session storage before upgrading Dioxus past 0.7.x

**What:** Before bumping `dioxus` past `=0.7.10`, confirm `ndk_context` is still initialized on Android, then re-run the relaunch-stays-signed-in phone check.

**Why:** `AndroidKeystoreStore` reaches the JavaVM through `ndk_context::android_context()`. On 0.7.10, tao 0.34.8 initializes it (`tao-0.34.8/src/platform_impl/android/ndk_glue.rs:220`). Tao 0.35, used by Dioxus 0.8, drops that call, and Dioxus 0.8 initializes it itself. A careless upgrade could silently break saved logins or crash on first Keystore use.

**Context:** Found in the eng review of `docs/designs/friend-info-and-persistent-login.md` (correction C1, decision D10, 2026-11-30). Where to start: grep the new tao/dioxus-desktop sources for `initialize_android_context`; if neither calls it, add a one-time init guarded against re-entry (it asserts when called twice). Check: sign in, force-stop, relaunch, and confirm the app opens on Friends.

**Effort:** S
**Priority:** P3
**Depends on:** Persistent login (Part 1 of the friend-info design) landed.
