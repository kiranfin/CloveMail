//! The files of a mail and its original: fetched, written beside the database and handed to
//! another app or to the place the user chooses.

use std::{fs, path::PathBuf};

use clove_core::mail::{Attachment, MessageKey, opens_safely};
use clove_flow::opened_files::{opened_folder, write_original};
use clove_ui::strings;
use gpui_kit::{AppContext as _, Context};

use super::{Phone, opened::Asked};
use crate::desk::Kept;

/// What is done with a file once it is there.
#[derive(Clone, Copy)]
enum Wanted {
    Open,
    Save,
}

impl Phone {
    fn file(&self, part: u32) -> Option<&Attachment> {
        let files = &self.shown()?.letter.files;
        files.iter().find(|file| file.part == part)
    }

    /// Opens a harmless file, and asks about one that could run something.
    pub(super) fn open_file(&mut self, part: u32, cx: &mut Context<Self>) {
        let Some(file) = self.file(part) else {
            return;
        };
        if opens_safely(&file.name) {
            self.fetch_file(part, Wanted::Open, cx);
        } else {
            self.ask(Asked::File(part), cx);
        }
    }

    pub(super) fn save_file(&mut self, part: u32, cx: &mut Context<Self>) {
        self.nav.sheet = None;
        self.fetch_file(part, Wanted::Save, cx);
    }

    /// The name of the file in `part`, for the sheet that asks about it.
    pub(super) fn file_name(&self, part: u32) -> Option<String> {
        self.file(part).map(|file| file.name.clone())
    }

    fn fetch_file(&mut self, part: u32, wanted: Wanted, cx: &mut Context<Self>) {
        let (Some(file), Some(opened), Some(shown)) = (self.file(part), &self.opened, self.shown())
        else {
            return;
        };
        let (name, account, key) = (file.name.clone(), shown.letter.account, opened.key);
        let folder = opened_folder(&self.device.database).join(format!("{key}-{part}"));
        let fetched = self
            .book
            .servers()
            .files(account, MessageKey(key), vec![part]);
        self.say(strings::SAVING_FILE.get(), cx);
        cx.spawn(async move |this, cx| {
            let data = match fetched.await {
                Ok(Ok(files)) => files.into_iter().next(),
                _ => None,
            };
            let path = folder.join(&name);
            let written = cx.background_spawn(async move {
                let data = data?;
                let write = fs::create_dir_all(&folder).and_then(|()| fs::write(&path, data));
                match write {
                    Ok(()) => Some(path),
                    Err(error) => {
                        tracing::warn!(kind = ?error.kind(), "a file was not written");
                        None
                    }
                }
            });
            let written = written.await;
            // Gone with the app if that ended meanwhile.
            let _ = this.update(cx, |this, cx| this.hand_over(written, name, wanted, cx));
        })
        .detach();
    }

    fn hand_over(
        &mut self,
        file: Option<PathBuf>,
        name: String,
        wanted: Wanted,
        cx: &mut Context<Self>,
    ) {
        let Some(file) = file else {
            let words = match wanted {
                Wanted::Open => strings::FILE_NOT_OPENED,
                Wanted::Save => strings::FILE_NOT_WRITTEN,
            };
            self.say(words.get(), cx);
            return;
        };
        match wanted {
            Wanted::Open => {
                if self.device.desk.open(&file) {
                    self.note = None;
                    cx.notify();
                } else {
                    self.say(strings::FILE_NOT_OPENED.get(), cx);
                }
            }
            Wanted::Save => self.keep(file, name, cx),
        }
    }

    fn keep(&mut self, file: PathBuf, name: String, cx: &mut Context<Self>) {
        self.note = None;
        let kept = self.device.desk.save(file.clone(), name.clone(), cx);
        cx.spawn(async move |this, cx| {
            let kept = kept.await;
            // The copy the user has is elsewhere now.
            if let Err(error) = fs::remove_file(&file) {
                tracing::warn!(kind = ?error.kind(), "a file of a mail stays");
            }
            let _ = this.update(cx, |this, cx| match kept {
                Kept::Saved => this.say(format!("{} {name}", strings::FILE_SAVED.get()), cx),
                Kept::Failed => this.say(strings::FILE_NOT_WRITTEN.get(), cx),
                Kept::Dropped => {}
            });
        })
        .detach();
        cx.notify();
    }

    /// Shows the cleaned HTML of the mail in the browser.
    pub(super) fn open_original(&mut self, cx: &mut Context<Self>) {
        self.nav.sheet = None;
        let (Some(opened), Some(shown)) = (&self.opened, self.shown()) else {
            return;
        };
        let Some(html) = &shown.letter.html else {
            return;
        };
        let written = write_original(
            &self.device.database,
            MessageKey(opened.key),
            html,
            &shown.letter.pictures,
        );
        let opened = match written {
            Ok(file) => self.device.desk.open(&file),
            Err(error) => {
                tracing::warn!(kind = ?error.kind(), "an original was not written");
                false
            }
        };
        if !opened {
            self.say(strings::FILE_NOT_OPENED.get(), cx);
        }
        self.changed(cx);
    }
}
