# Debug APK for an arm64 phone, with the VRCPulse launcher icon.
# dx can't set a custom Android icon (0.7.10), so: dx build, patch res, re-run Gradle.
# Output: target\dx\vrcpulse\debug\android\app\app\build\outputs\apk\debug\app-debug.apk
#
# Native commands are checked through $LASTEXITCODE, not $ErrorActionPreference = 'Stop':
# in Windows PowerShell 5.1, Stop turns any stderr line from dx (even a warning) into a
# terminating error whenever the script's output is redirected or captured.
$repo = Split-Path -Parent $PSScriptRoot
Set-Location $repo -ErrorAction Stop

# dx regenerates its default ic_launcher.webp in the existing Gradle project and runs
# Gradle itself, so the ic_launcher.png left by a previous android_icon.py run would
# give two ic_launcher resources and fail with "Duplicate resources".
$res = 'target\dx\vrcpulse\debug\android\app\app\src\main\res'
if (Test-Path $res) {
    Get-ChildItem "$res\mipmap-*\ic_launcher.png" | Remove-Item -Force -ErrorAction Stop
}

dx build --package vrcpulse --platform android --target aarch64-linux-android --no-default-features --features mobile
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

python scripts\android_icon.py
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Push-Location target\dx\vrcpulse\debug\android\app -ErrorAction Stop
try {
    .\gradlew.bat assembleDebug --quiet
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Pop-Location
}
Write-Host "APK: target\dx\vrcpulse\debug\android\app\app\build\outputs\apk\debug\app-debug.apk"
