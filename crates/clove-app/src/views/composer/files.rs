//! The files of the mail: adding them by dialog, by dropping and by pasting, taking them off
//! again, and what is said about their size.

use std::{fs, path::PathBuf};

use clove_core::{
    compose::{DraftFile, SizeNote, size_note},
    mail::{AccountId, file_size},
};
use clove_store::MailStore;
use gpui_kit::{
    AnyElement, ClipboardEntry, Context, ImageFormat, IntoElement as _, ParentElement as _,
    PathPromptOptions, SharedString, Styled as _, div, px,
};

use super::Composer;
use crate::{
    components::{AttachmentChip, IconButton, banner},
    strings,
};

/// A larger file is not even read; no mail server takes it, and it would fill the memory.
const LARGEST: u64 = 100 * 1024 * 1024;

/// What the server of an account is known to take.
pub(super) fn size_limit(database: &std::path::Path, account: AccountId) -> Option<u64> {
    let found = MailStore::open(database).and_then(|store| store.size_limit(account));
    found
        .inspect_err(|error| tracing::warn!(%error, "the size limit is not known"))
        .ok()
        .flatten()
}

/// The ending of a pasted picture.
fn ending(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Jpeg => "jpg",
        ImageFormat::Webp => "webp",
        ImageFormat::Gif => "gif",
        ImageFormat::Svg => "svg",
        ImageFormat::Bmp => "bmp",
        ImageFormat::Tiff => "tiff",
        _ => "png",
    }
}

impl Composer {
    /// Asks which files to attach.
    pub(crate) fn pick_files(cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: None,
        });
        cx.spawn(async move |composer, cx| {
            // Without files the user thought better of it.
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            // The composer is gone if its tab was closed while the dialog was open.
            let _ = composer.update(cx, |this, cx| this.add_paths(&paths, cx));
        })
        .detach();
    }

    /// Attaches copies of these files.
    pub(super) fn add_paths(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        self.file_trouble = None;
        for path in paths {
            let name = path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
            let size = fs::metadata(path).map(|found| (found.is_file(), found.len()));
            match size {
                Ok((true, size)) if size > LARGEST => {
                    self.trouble_with(strings::FAR_TOO_LARGE, &name);
                }
                Ok((true, _)) => match fs::read(path) {
                    Ok(data) => self.keep(&name, &data),
                    Err(error) => {
                        tracing::warn!(kind = ?error.kind(), "a file cannot be attached");
                        self.trouble_with(strings::NOT_ATTACHED, &name);
                    }
                },
                _ => self.trouble_with(strings::NOT_ATTACHED, &name),
            }
        }
        self.files_changed(cx);
    }

    /// Attaches what is on the clipboard if that is files or a picture. `false` leaves the
    /// pasting to the field that has the keyboard.
    pub(super) fn paste_files(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(item) = cx.read_from_clipboard() else {
            return false;
        };
        let text = item.text().is_some_and(|text| !text.is_empty());
        let mut paths = Vec::new();
        let mut picture = None;
        for entry in item.entries() {
            match entry {
                ClipboardEntry::ExternalPaths(found) => paths.extend_from_slice(found.paths()),
                ClipboardEntry::Image(image) if !text => picture = Some(image),
                _ => {}
            }
        }
        if !paths.is_empty() {
            self.add_paths(&paths, cx);
        } else if let Some(image) = picture {
            let name = format!("{}.{}", strings::PASTED_PICTURE, ending(image.format));
            self.file_trouble = None;
            self.keep(&name, &image.bytes);
            self.files_changed(cx);
        } else {
            return false;
        }
        true
    }

    fn keep(&mut self, name: &str, data: &[u8]) {
        let kept =
            MailStore::open(&self.database).and_then(|store| store.keep_file(name, None, data));
        match kept {
            Ok(file) => self.files.push(file),
            Err(error) => {
                tracing::warn!(%error, "a file was not attached");
                self.trouble_with(strings::NOT_ATTACHED, name);
            }
        }
    }

    fn trouble_with(&mut self, what: strings::Text, name: &str) {
        self.file_trouble = Some(format!("{what} {name}").into());
    }

    /// Writes a change of the files at once, unlike typing.
    fn files_changed(&mut self, cx: &mut Context<Self>) {
        self.save(cx);
        cx.notify();
    }

    fn remove_file(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.files.len() {
            self.files.remove(index);
            self.file_trouble = None;
            self.files_changed(cx);
        }
    }

    /// What is said about the files: that one was not taken, or that they are large.
    fn file_line(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let decimal = strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.');
        let text: SharedString = match &self.file_trouble {
            Some(trouble) => trouble.clone(),
            None => match size_note(&self.files, self.limit)? {
                SizeNote::OverLimit(limit) => {
                    format!("{} {}", strings::OVER_LIMIT, file_size(limit, decimal)).into()
                }
                SizeNote::Large => strings::LARGE_MAIL.into(),
            },
        };
        Some(banner("file-note", "warn", text, None, cx))
    }

    fn chip(index: usize, file: &DraftFile, cx: &mut Context<Self>) -> AnyElement {
        let decimal = strings::DECIMAL_SIGN.get().chars().next().unwrap_or('.');
        let number = index as u64;
        let composer = cx.entity().downgrade();
        let remove = IconButton::new(
            ("remove-file", number),
            "close",
            strings::REMOVE_FILE,
            move |_, _, cx| {
                // The window is closing if the composer is gone.
                let _ = composer.update(cx, |this, cx| this.remove_file(index, cx));
            },
        );
        let size = file_size(file.size, decimal);
        let chip = AttachmentChip::still(("draft-file", number), file.name.clone(), size);
        div()
            .min_w_0()
            .max_w(px(420.))
            .child(chip.beside(remove))
            .into_any_element()
    }

    /// The files below the text, if there are any or something is to say about one.
    pub(super) fn files_area(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let line = self.file_line(cx);
        if line.is_none() && self.files.is_empty() {
            return None;
        }
        let chips: Vec<_> = self
            .files
            .iter()
            .enumerate()
            .map(|(index, file)| Self::chip(index, file, cx))
            .collect();
        let chips = div().flex().flex_wrap().gap(px(8.)).children(chips);
        let area = div().flex().flex_col().flex_shrink_0().gap(px(8.));
        Some(area.children(line).child(chips).into_any_element())
    }
}
