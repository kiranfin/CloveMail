//! What the list of mails shows: the inboxes, the inbox of one address, or one folder.

use std::sync::Arc;

use clove_core::{
    kinds::Kind,
    mail::{AccountId, Action, FolderId, FolderRole, MessageKey},
};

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
