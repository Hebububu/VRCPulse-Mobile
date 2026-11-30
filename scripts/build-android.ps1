# Debug APK for an arm64 phone, with the VRCPulse launcher icon.
# dx can't set a custom Android icon (0.7.10), so: dx build, patch res, re-run Gradle.
# Output: target\dx\vrcpulse\debug\android\app\app\build\outputs\apk\debug\app-debug.apk
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo

dx build --package vrcpulse --platform android --target aarch64-linux-android --no-default-features --features mobile
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

python scripts\android_icon.py
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Push-Location target\dx\vrcpulse\debug\android\app
try {
    .\gradlew.bat assembleDebug --quiet
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
Write-Host "APK: target\dx\vrcpulse\debug\android\app\app\build\outputs\apk\debug\app-debug.apk"
