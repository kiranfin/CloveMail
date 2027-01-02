# Builds the app for the phone. It needs the Android SDK with NDK 27.1, Java 17, `cargo-ndk` and
# the Rust targets `aarch64-linux-android` and `x86_64-linux-android`.
#
# "Clove Mail Dev", installed and started if adb sees a phone, beside the real app:
#   powershell -ExecutionPolicy Bypass -File crates\clove-android\build.ps1
# The real app, signed with its own key and handed to the Kiranfin Store, never installed here:
#   powershell -ExecutionPolicy Bypass -File crates\clove-android\build.ps1 -Upload
param([switch]$Upload)
$ErrorActionPreference = 'Stop'
if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk" }
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\27.1.12297006"
$adb = "$env:ANDROID_HOME\platform-tools\adb.exe"
$app = 'de.kiranfin.clovemail'
$store = "$env:USERPROFILE\.claude\skills\kiranfin-store-setup\upload.mjs"
$versionCode = 1
Set-Location $PSScriptRoot

if ($Upload) {
    # Asked first, so that a missing key or store does not show only after minutes of building.
    $kiranfin = if ($env:KIRANFIN_HOME) { $env:KIRANFIN_HOME } else { "$env:USERPROFILE\.kiranfin" }
    foreach ($file in 'release.jks', 'signing.properties') {
        if (-not (Test-Path "$kiranfin\keys\$app\$file")) { throw "The release key is not complete: $kiranfin\keys\$app\$file is missing." }
    }
    $versionCode = node $store next $app
    if ($LASTEXITCODE -ne 0) { exit 1 }
}

cargo ndk -t arm64-v8a -t x86_64 --platform 31 -o android\app\src\main\jniLibs build -p clove-android --release --locked
if ($LASTEXITCODE -ne 0) { exit 1 }

$metadata = cargo metadata --format-version 1 --locked --filter-platform aarch64-linux-android | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit 1 }
$manifest = ($metadata.packages | Where-Object name -eq 'gpui-mobile').manifest_path
$gpuiMobile = (Split-Path $manifest) -replace '\\', '/'

$task = if ($Upload) { 'assembleRelease' } else { 'assembleDev' }
Set-Location android
.\gradlew.bat $task "-PgpuiMobile=$gpuiMobile" "-PversionCode=$versionCode" --console=plain
if ($LASTEXITCODE -ne 0) { exit 1 }

if ($Upload) {
    # Checks the key and the number once more, in the finished file.
    node $store push app\build\outputs\apk\release\app-release.apk
    exit $LASTEXITCODE
}

if (-not (& $adb devices | Select-String "`tdevice$")) {
    'No phone found. The app is in android\app\build\outputs\apk\dev.'
    exit 0
}
& $adb install -r app\build\outputs\apk\dev\app-dev.apk
if ($LASTEXITCODE -ne 0) { exit 1 }
& $adb shell am start -n "$app.dev/dev.gpui.mobile.GpuiActivity"
