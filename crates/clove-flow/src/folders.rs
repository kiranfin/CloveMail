//! What a folder is called and which sign it has.

use clove_core::mail::{FolderRole, clean_name, decode_folder_name};
use clove_store::Folder;
use clove_ui::strings;
use gpui_kit::SharedString;

/// What a folder is called: by its use, or by its own name, which is from a server and
/// cleaned here.
#[must_use]
pub fn folder_label(role: Option<FolderRole>, name: &str) -> SharedString {
    match role {
        Some(FolderRole::Inbox) => strings::FOLDER_INBOX.into(),
        Some(FolderRole::Drafts) => strings::DRAFTS.into(),
        Some(FolderRole::Sent) => strings::FOLDER_SENT.into(),
        Some(FolderRole::Archive) => strings::FOLDER_ARCHIVE.into(),
        Some(FolderRole::Spam) => strings::FOLDER_SPAM.into(),
        Some(FolderRole::Trash) => strings::FOLDER_TRASH.into(),
        None => clean_name(name).into(),
    }
}

/// The last level of the name of a folder, as a person reads it. Not cleaned yet.
#[must_use]
pub fn last_level(folder: &Folder) -> String {
    let by = folder.delimiter.as_deref().filter(|by| !by.is_empty());
    let last = by.and_then(|by| folder.name.rsplit(by).find(|level| !level.is_empty()));
    decode_folder_name(last.unwrap_or(&folder.name))
}

/// What a folder of the store is called.
#[must_use]
pub fn folder_title(folder: &Folder) -> SharedString {
    folder_label(folder.role, &last_level(folder))
}

/// The sign of a folder.
#[must_use]
pub const fn folder_glyph(role: Option<FolderRole>) -> &'static str {
    match role {
        Some(FolderRole::Inbox) => "inbox",
        Some(FolderRole::Drafts) => "compose",
        Some(FolderRole::Sent) => "sent",
        Some(FolderRole::Archive) => "archive",
        Some(FolderRole::Spam) => "spam",
        Some(FolderRole::Trash) => "trash",
        None => "folder",
    }
}
