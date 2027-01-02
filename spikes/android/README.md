# Android test for Clove Mail's components

Throwaway. It compiles `mail_row`, `text_field` and the theme straight from
`crates/clove-app` and shows a search field above 500 invented mails. It answers one question:
do scrolling, touch and the keyboard feel good enough on a phone? Delete `spikes/` when that
is answered.

It needs the Android SDK with NDK 27.1, Java 17, the Rust targets `aarch64-linux-android`
and `x86_64-linux-android`, `cargo-ndk`, and the host library:

    git -c core.longpaths=true clone https://github.com/longbridge/gpui-mobile upstream/gpui-mobile
    git -C upstream/gpui-mobile checkout 7548ebc

`project/` is a trimmed copy of that repository's `example/android/gradle`.

Build, install and start on a phone with USB debugging:

    powershell -ExecutionPolicy Bypass -File build.ps1

Logs: `adb logcat -s clove-spike`.

Since phase 1 of `docs/plans/mobile.md` it shows the approved inbox layout and needs `vendor/` (copies of `gpui-pre`
and `gpui-pre-wgpu` 0.3.10 with `docs/trials/android-scrolling/gpui.patch`) and `upstream/gpui-mobile` with
`gpui-mobile.patch`. Results: `docs/trials/android-scrolling.md`.
