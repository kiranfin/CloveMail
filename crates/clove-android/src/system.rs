//! What the app asks of Android itself.

use ::jni::{jni_sig, jni_str};
use gpui_mobile::{
    StatusBarContentStyle, SystemChromeStyle, android::jni,
    set_system_chrome_with_navigation_bar_style,
};

/// Lets certificates be checked the way Android does it. Without this no server is trusted.
///
/// # Errors
///
/// Says what Android did not give.
pub fn trust_as_android_does() -> Result<(), String> {
    jni::with_env(|env| {
        let activity = jni::activity(env)?;
        let started = (|| {
            let app = env
                .call_method(
                    &activity,
                    jni_str!("getApplicationContext"),
                    jni_sig!("()Landroid/content/Context;"),
                    &[],
                )?
                .l()?;
            rustls_platform_verifier::android::init_with_env(env, app)
        })();
        started.map_err(|error: ::jni::errors::Error| error.to_string())
    })
}

/// How much larger than usual the user wants text.
pub fn text_scale() -> f32 {
    let asked = jni::with_env(|env| {
        let activity = jni::activity(env)?;
        let scale = (|| {
            let resources = env
                .call_method(
                    &activity,
                    jni_str!("getResources"),
                    jni_sig!("()Landroid/content/res/Resources;"),
                    &[],
                )?
                .l()?;
            let configuration = env
                .call_method(
                    &resources,
                    jni_str!("getConfiguration"),
                    jni_sig!("()Landroid/content/res/Configuration;"),
                    &[],
                )?
                .l()?;
            env.get_field(&configuration, jni_str!("fontScale"), jni_sig!("F"))?
                .f()
        })();
        scale.map_err(|error: ::jni::errors::Error| error.to_string())
    });
    asked.unwrap_or_else(|error| {
        log::warn!("the size of text could not be asked for: {error}");
        1.0
    })
}

/// Dark icons in the bars of the system on a light scheme, light ones on a dark one.
pub fn icons_for(light: bool) {
    let style = if light {
        StatusBarContentStyle::Dark
    } else {
        StatusBarContentStyle::Light
    };
    let chrome = SystemChromeStyle {
        status_bar_color: None,
        status_bar_style: style,
        navigation_bar_color: None,
    };
    set_system_chrome_with_navigation_bar_style(&chrome, style);
}
