# Development

Your new bare-bones project includes minimal organization with a single `main.rs` file and a few assets.

```
project/
├─ assets/ # Any assets that are used by the app should be placed here
├─ src/
│  ├─ main.rs # main.rs is the entry point to your application and currently contains all components for the app
├─ Cargo.toml # The Cargo.toml file defines the dependencies and feature flags for your project
```



### Serving Your App

Run the following command in the root of your project to start developing with the default platform:

```bash
dx serve
```

To run for a different platform, use the `--platform platform` flag. E.g.
```bash
dx serve --platform desktop
```



## Android

Debug build for a physical arm64 phone over USB. Run every command from **PowerShell**
at the workspace root, not Git Bash: dx rewrites path separators when `MSYSTEM` is set.

### One-time setup (Windows)

- JDK 17: `winget install Microsoft.OpenJDK.17`
- Android SDK in `%LOCALAPPDATA%\Android\Sdk`, from Android Studio or the standalone
  command-line tools, with `platform-tools`, `platforms;android-35`, `build-tools;35.0.0`
  and **exactly one** NDK, r28 or newer (`ndk;28.2.13676358`). dx picks the last NDK folder
  by name when `NDK_HOME` isn't set.
- User environment variables: `ANDROID_HOME` (the SDK), `NDK_HOME` (the NDK folder),
  `JAVA_HOME` (the JDK), and `%ANDROID_HOME%\platform-tools` on `PATH` for `adb`.
- `rustup target add aarch64-linux-android`
- On the phone, turn on Developer options and then USB debugging. `adb devices` should list it as `device`.

### Build and run

```powershell
dx serve --package vrcpulse --platform android --target aarch64-linux-android --device --no-default-features --features mobile
```

Build the APK with the VRCPulse launcher icon without a phone attached:

```powershell
.\scripts\build-android.ps1
```

The APK lands in `target/dx/vrcpulse/debug/android/app/app/build/outputs/apk/debug/app-debug.apk`.
dx regenerates that Gradle project on every build. The script applies the custom
launcher resources and rebuilds the APK.

Notes:
- Always pass `--target aarch64-linux-android`. With no device attached, dx on an x64
  host can default to x86_64.
- `Dioxus.toml` sets `compile_sdk = 35`, because dx 0.7.10's Gradle template pulls Material 1.13.0,
  and `min_sdk = 28` together with `android_min_sdk_version = 28`, so the APK's minSdk
  matches the API level the Rust code is linked against.
- The session lives in memory on Android until the Keystore shim lands (T16). The app
  says "Signed in until the app closes" after sign-in.

## iOS Home Screen icon

On macOS with Xcode installed, run this after `dx build` for iOS and before
installing or packaging the `.app`:

```sh
python3 scripts/ios_icon.py path/to/VRCPulse.app
```

This compiles the icon catalog into the bundle and signs it for Simulator use.
For an already signed device build, pass `--device-identity "Apple Development: …"`
with the signing identity that matches the provisioning profile.
