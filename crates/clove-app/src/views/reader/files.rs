//! Saving a file of a mail: where to, then from the server onto the disk, with the mark
//! Windows gives files from the internet.

use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

use clove_core::mail::{Attachment, file_size};
use gpui_kit::{
    AnyElement, AppContext as _, Context, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, div, px,
};

use super::{Reader, reason};
use crate::{
    components::{AttachmentChip, banner},
    data::downloads_folder,
    strings,
};

/// How the saving of a file goes.
pub(super) enum Saving {
    UnderWay,
    Done(SharedString),
    Failed(strings::Text),
}

/// Writes the file and marks it as one from the internet, so that Windows and Office treat it
/// with care.
fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    fs::write(path, data)?;
    let mut mark = OsString::from(path);
    mark.push(":Zone.Identifier");
    // A drive without such marks, such as a stick with FAT, still gets the file.
    if let Err(error) = fs::write(PathBuf::from(mark), "[ZoneTransfer]\r\nZoneId=3\r\n") {
        tracing::warn!(kind = ?error.kind(), "a saved file has no mark");
    }
    Ok(())
}

impl Reader {
    /// Asks where to, and saves the file in `part` of the shown mail there.
    fn save_file(&mut self, part: u32, name: &str, cx: &mut Context<Self>) {
        let Some((key, account)) = &self.shown else {
            return;
        };
        let (key, account) = (*key, account.id);
        let chosen = cx.prompt_for_new_path(&downloads_folder(), Some(name));
        let servers = Arc::clone(&self.servers);
        cx.spawn(async move |reader, cx| {
            // Without a place the user thought better of it.
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            let name: SharedString = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
                .into();
            // The window is closing if the reader is gone; the file is saved all the same.
            let _ = reader.update(cx, |this, cx| this.saved(Saving::UnderWay, cx));
            let saved = match servers.file(account, key, part).await {
                Ok(Ok(data)) => {
                    let written = cx.background_spawn(async move { write(&path, &data) });
                    written.await.map_err(|error| {
                        tracing::warn!(kind = ?error.kind(), "a file was not saved");
                        strings::FILE_NOT_WRITTEN
                    })
                }
                Ok(Err(error)) => Err(reason(error)),
                // A dropped answer means the sync thread is gone.
                Err(_) => Err(strings::MAIL_OFFLINE),
            };
            let saved = saved.map_or_else(Saving::Failed, |()| Saving::Done(name));
            let _ = reader.update(cx, |this, cx| this.saved(saved, cx));
        })
        .detach();
    }

    fn saved(&mut self, saving: Saving, cx: &mut Context<Self>) {
        self.saving = Some(saving);
        cx.notify();
    }

    /// The line about the file that is or was saved.
    pub(super) fn saving_line(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let (glyph, text): (_, SharedString) = match self.saving.as_ref()? {
            Saving::UnderWay => ("clip", strings::SAVING_FILE.into()),
            Saving::Done(name) => {
                let text = format!("{} {name}", strings::FILE_SAVED);
                ("check", text.into())
            }
            Saving::Failed(why) => {
                let text = if *why == strings::FILE_NOT_WRITTEN {
                    why.get().to_owned()
                } else {
                    format!("{} {why}", strings::FILE_NOT_WRITTEN)
                };
                ("warn", text.into())
            }
        };
        Some(banner("file-line", glyph, text, None, cx))
    }

    /// A chip for each file of the mail.
    pub(super) fn chips(files: &[Attachment], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let decimal = strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.');
        let chips = files.iter().map(|file| {
            let (part, name) = (file.part, file.name.clone());
            let save = cx.listener(move |this: &mut Self, _, _, cx| {
                this.save_file(part, &name, cx);
            });
            let size = file_size(file.size, decimal);
            let id = ("attachment", u64::from(part));
            let chip = AttachmentChip::new(id, file.name.clone(), size, strings::SAVE_FILE, save);
            div()
                .min_w_0()
                .max_w(px(420.))
                .child(chip)
                .into_any_element()
        });
        chips.collect()
    }
}
