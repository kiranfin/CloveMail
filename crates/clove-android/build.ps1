# Builds the app for the phone and, if adb sees one, installs and starts it. It needs the
# Android SDK with NDK 27.1, Java 17, `cargo-ndk` and the Rust targets `aarch64-linux-android`
# and `x86_64-linux-android`.
#   powershell -ExecutionPolicy Bypass -File crates\clove-android\build.ps1
$ErrorActionPreference = 'Stop'
if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk" }
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.1.12297006"
$adb = "$env:ANDROID_HOME\platform-tools\adb.exe"
Set-Location $PSScriptRoot

cargo ndk -t arm64-v8a -t x86_64 --platform 31 -o android\app\src\main\jniLibs build -p clove-android --release --locked
if ($LASTEXITCODE -ne 0) { exit 1 }

$metadata = cargo metadata --format-version 1 --locked --filter-platform aarch64-linux-android | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit 1 }
$manifest = ($metadata.packages | Where-Object name -eq 'gpui-mobile').manifest_path
$gpuiMobile = (Split-Path $manifest) -replace '\\', '/'

Set-Location android
.\gradlew.bat assembleRelease "-PgpuiMobile=$gpuiMobile" --console=plain
if ($LASTEXITCODE -ne 0) { exit 1 }

if (-not (& $adb devices | Select-String "`tdevice$")) {
    'No phone found. The app is in android\app\build\outputs\apk\release.'
    exit 0
}
& $adb install -r app\build\outputs\apk\release\app-release.apk
if ($LASTEXITCODE -ne 0) { exit 1 }
& $adb shell am start -n dev.clovemail.showcase/dev.gpui.mobile.GpuiActivity
