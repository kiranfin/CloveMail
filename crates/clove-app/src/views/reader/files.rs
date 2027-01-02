//! The files of a mail: opening one that is harmless, and saving any of them, from the server
//! onto the disk with the mark Windows gives files from the internet.

use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
    sync::Arc,
};

use clove_core::mail::{Attachment, file_size, opens_safely};
use clove_sync::SyncError;
use gpui_kit::{
    AnyElement, AppContext as _, Context, IntoElement as _, ParentElement as _, SharedString,
    Styled as _, div, px,
};

use super::{Reader, opened_files::opened_folder, reason};
use crate::{
    components::{AttachmentChip, IconButton, banner},
    data::downloads_folder,
    strings,
};

/// How the saving of a file goes.
pub(super) enum Saving {
    UnderWay,
    Done(SharedString),
    Failed(strings::Text),
    /// It is of a kind that is not opened.
    Blocked,
    /// Why it was not opened.
    NotOpened(strings::Text),
}

/// Writes the file and marks it as one from the internet, so that Windows and Office treat it
/// with care. `false` if the drive takes no such marks.
fn write(path: &Path, data: &[u8]) -> io::Result<bool> {
    fs::write(path, data)?;
    let mut mark = OsString::from(path);
    mark.push(":Zone.Identifier");
    let marked = fs::write(PathBuf::from(mark), "[ZoneTransfer]\r\nZoneId=3\r\n");
    if let Err(error) = &marked {
        tracing::warn!(kind = ?error.kind(), "a saved file has no mark");
    }
    Ok(marked.is_ok())
}

/// Writes a file to be opened into a folder of its own. Without its mark it is not opened.
fn write_to_open(folder: &Path, name: &str, data: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let path = folder.join(name);
    if write(&path, data)? {
        Ok(path)
    } else {
        fs::remove_file(&path)?;
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// The one file that was asked for, or why it is not there, in words.
fn arrived(
    answer: Result<Result<Vec<Vec<u8>>, SyncError>, impl Sized>,
) -> Result<Vec<u8>, strings::Text> {
    match answer {
        Ok(Ok(files)) => files.into_iter().next().ok_or(strings::MAIL_GONE),
        Ok(Err(error)) => Err(reason(error)),
        // A dropped answer means the sync thread is gone.
        Err(_) => Err(strings::MAIL_OFFLINE),
    }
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
            let fetched = arrived(servers.files(account, key, vec![part]).await);
            let saved = match fetched {
                Ok(data) => {
                    let written = cx.background_spawn(async move { write(&path, &data) });
                    written.await.map_err(|error| {
                        tracing::warn!(kind = ?error.kind(), "a file was not saved");
                        strings::FILE_NOT_WRITTEN
                    })
                }
                Err(why) => Err(why),
            };
            let saved = saved.map_or_else(Saving::Failed, |_| Saving::Done(name));
            let _ = reader.update(cx, |this, cx| this.saved(saved, cx));
        })
        .detach();
    }

    /// Fetches the file in `part` and hands it to the program Windows has for it.
    fn open_file(&mut self, part: u32, name: String, cx: &mut Context<Self>) {
        let Some((key, account)) = &self.shown else {
            return;
        };
        let (key, account) = (*key, account.id);
        if !opens_safely(&name) {
            self.saved(Saving::Blocked, cx);
            return;
        }
        let folder = opened_folder(&self.database).join(format!("{}-{part}", key.0));
        let fetched = self.servers.files(account, key, vec![part]);
        self.saved(Saving::UnderWay, cx);
        cx.spawn(async move |reader, cx| {
            let opened = match arrived(fetched.await) {
                Ok(data) => {
                    let written =
                        cx.background_spawn(async move { write_to_open(&folder, &name, &data) });
                    written.await.map_err(|error| {
                        tracing::warn!(kind = ?error.kind(), "a file was not opened");
                        strings::FILE_NOT_OPENED
                    })
                }
                Err(why) => Err(why),
            };
            // The window is closing if the reader is gone.
            let _ = reader.update(cx, |this, cx| {
                match opened {
                    Ok(path) => {
                        this.saving = None;
                        cx.open_with_system(&path);
                    }
                    Err(why) => this.saving = Some(Saving::NotOpened(why)),
                }
                cx.notify();
            });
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
            Saving::Blocked => ("warn", strings::FILE_BLOCKED.into()),
            Saving::NotOpened(why) => {
                let text = if *why == strings::FILE_NOT_OPENED {
                    why.get().to_owned()
                } else {
                    format!("{} {why}", strings::FILE_NOT_OPENED)
                };
                ("warn", text.into())
            }
        };
        Some(banner("file-line", glyph, text, None, cx))
    }

    /// A chip for each file of the mail: a click opens it, the button beside saves it.
    pub(super) fn chips(files: &[Attachment], cx: &mut Context<Self>) -> Vec<AnyElement> {
        let decimal = strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.');
        let chips = files.iter().map(|file| {
            let (part, name) = (file.part, file.name.clone());
            let open = cx.listener(move |this: &mut Self, _, _, cx| {
                this.open_file(part, name.clone(), cx);
            });
            let (reader, name) = (cx.entity().downgrade(), file.name.clone());
            let save = IconButton::new(
                ("save-file", u64::from(part)),
                "download",
                strings::SAVE_FILE,
                move |_, _, cx| {
                    // The window is closing if the reader is gone.
                    let _ = reader.update(cx, |this, cx| this.save_file(part, &name, cx));
                },
            );
            let size = file_size(file.size, decimal);
            let id = ("attachment", u64::from(part));
            let does = strings::OPEN_FILE;
            let chip = AttachmentChip::new(id, file.name.clone(), size, does, open);
            div()
                .min_w_0()
                .max_w(px(420.))
                .child(chip.beside(save))
                .into_any_element()
        });
        chips.collect()
    }
}
