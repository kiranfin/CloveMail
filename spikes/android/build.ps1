# Builds the test app and installs it on the phone or emulator that adb sees.
$ErrorActionPreference = 'Stop'
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.1.12297006"
$adb = "$env:ANDROID_HOME\platform-tools\adb.exe"
Set-Location $PSScriptRoot
cargo ndk -t arm64-v8a -t x86_64 --platform 31 -o project\app\src\main\jniLibs build --release
if ($LASTEXITCODE -ne 0) { exit 1 }
Set-Location project
.\gradlew.bat assembleRelease --console=plain
if ($LASTEXITCODE -ne 0) { exit 1 }
& $adb install -r app\build\outputs\apk\release\app-release.apk
if ($LASTEXITCODE -ne 0) { exit 1 }
& $adb shell am start -n dev.clovemail.spike/dev.gpui.mobile.GpuiActivity
