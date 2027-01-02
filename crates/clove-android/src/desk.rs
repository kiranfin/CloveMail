//! The other apps of the phone, reached through `Handover.java`.

use std::path::{Path, PathBuf};

use ::jni::{JValue, jni_sig, jni_str, strings::JNIStr};
use clove_mobile::desk::{Desk, Kept};
use gpui_kit::{App, AppContext as _, Task};
use gpui_mobile::android::jni;

const CLASS: &str = "de.kiranfin.clovemail.Handover";

/// What `Handover.save` answers with.
const DROPPED: i32 = 0;
const SAVED: i32 = 1;

/// Calls a method of `Handover` that takes the activity and texts, and reads its answer with
/// `read`.
fn call<T>(
    method: &'static JNIStr,
    signature: ::jni::signature::MethodSignature<'static, 'static>,
    texts: &[&str],
    read: impl FnOnce(::jni::JValueOwned<'_>) -> Result<T, ::jni::errors::Error>,
) -> Result<T, String> {
    jni::with_env(|env| {
        let class = jni::find_app_class(env, CLASS)?;
        let activity = jni::activity(env)?;
        let mut handed = Vec::with_capacity(texts.len());
        for text in texts {
            handed.push(env.new_string(text).map_err(|error| error.to_string())?);
        }
        let mut arguments = vec![JValue::Object(&activity)];
        arguments.extend(handed.iter().map(|text| JValue::Object(text)));
        let answer = env
            .call_static_method(&class, method, signature, &arguments)
            .and_then(read);
        answer.map_err(|error| {
            env.exception_clear();
            error.to_string()
        })
    })
}

/// The apps of this phone.
pub struct Apps;

impl Desk for Apps {
    fn open(&self, file: &Path) -> bool {
        let path = file.to_string_lossy();
        let opened = call(
            jni_str!("open"),
            jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)Z"),
            &[&path],
            |answer| answer.z(),
        );
        opened.unwrap_or_else(|error| {
            log::warn!("a file could not be opened: {error}");
            false
        })
    }

    fn save(&self, file: PathBuf, name: String, cx: &App) -> Task<Kept> {
        // The call waits for the user, so it is not made on the window thread.
        cx.background_spawn(async move {
            let path = file.to_string_lossy();
            let answer = call(
                jni_str!("save"),
                jni_sig!("(Landroid/app/Activity;Ljava/lang/String;Ljava/lang/String;)I"),
                &[&path, &name],
                |answer| answer.i(),
            );
            match answer {
                Ok(SAVED) => Kept::Saved,
                Ok(DROPPED) => Kept::Dropped,
                Ok(_) => Kept::Failed,
                Err(error) => {
                    log::warn!("a file could not be saved: {error}");
                    Kept::Failed
                }
            }
        })
    }

    fn share(&self, text: &str) {
        let shared = call(
            jni_str!("share"),
            jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)V"),
            &[text],
            |_| Ok(()),
        );
        if let Err(error) = shared {
            log::warn!("text could not be shared: {error}");
        }
    }
}
