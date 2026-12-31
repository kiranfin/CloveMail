//! What the list of mails shows: the inboxes, the inbox of one address, or one folder.

use std::sync::Arc;

use clove_core::{
    kinds::Kind,
    mail::{AccountId, Action, FolderId, FolderRole, MessageKey, clean_name, decode_folder_name},
};
use clove_store::Folder;
use gpui_kit::SharedString;

use crate::strings;

/// One folder, as much of it as its page needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FolderPlace {
    pub(crate) account: AccountId,
    pub(crate) id: FolderId,
    pub(crate) role: Option<FolderRole>,
    /// The name of one of the user's own.
    pub(crate) name: String,
}

impl FolderPlace {
    /// Whether nothing keeps it up to date while it is not looked at.
    pub(crate) fn unwatched(&self) -> bool {
        unwatched(self.role)
    }
}

/// The same for any folder with this use.
pub(super) fn unwatched(role: Option<FolderRole>) -> bool {
    !matches!(
        role,
        Some(FolderRole::Inbox | FolderRole::Sent | FolderRole::Drafts)
    )
}

/// What is listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Place {
    /// The inboxes of all addresses together.
    #[default]
    All,
    /// The inbox of one address.
    Address(AccountId),
    /// One folder of an address.
    Folder(FolderPlace),
    /// What the search finds.
    Search,
    /// The new mails of one kind, as the start page counted them.
    Waiting(Kind, Arc<[MessageKey]>),
}

impl Place {
    /// The address it belongs to.
    pub(crate) fn account(&self) -> Option<AccountId> {
        match self {
            Self::All | Self::Search | Self::Waiting(..) => None,
            Self::Address(account) => Some(*account),
            Self::Folder(folder) => Some(folder.account),
        }
    }

    pub(crate) fn folder(&self) -> Option<&FolderPlace> {
        match self {
            Self::Folder(folder) => Some(folder),
            _ => None,
        }
    }

    /// Why `action` cannot be done with the mails here: they are where it would take them.
    pub(crate) fn forbids(&self, action: Action) -> Option<strings::Text> {
        let role = self.folder()?.role?;
        match (role, action) {
            (FolderRole::Archive, Action::Archive) => Some(strings::ALREADY_ARCHIVED),
            (FolderRole::Trash, Action::Trash) => Some(strings::ALREADY_TRASHED),
            _ => None,
        }
    }
}

/// What a folder is called: by its use, or by its own name, which is from a server and
/// cleaned here.
pub(crate) fn folder_label(role: Option<FolderRole>, name: &str) -> SharedString {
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
pub(super) fn last_level(folder: &Folder) -> String {
    let by = folder.delimiter.as_deref().filter(|by| !by.is_empty());
    let last = by.and_then(|by| folder.name.rsplit(by).find(|level| !level.is_empty()));
    decode_folder_name(last.unwrap_or(&folder.name))
}

/// What a folder of the store is called.
pub(crate) fn folder_title(folder: &Folder) -> SharedString {
    folder_label(folder.role, &last_level(folder))
}

/// The sign of a folder.
pub(crate) const fn folder_glyph(role: Option<FolderRole>) -> &'static str {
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
