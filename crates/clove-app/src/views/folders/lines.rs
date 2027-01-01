//! One line for each address and, below an opened one, for each of its folders.

use std::{
    collections::{HashMap, HashSet},
    hash::{DefaultHasher, Hash as _, Hasher as _},
};

use clove_core::mail::{
    Account, AccountId, AddressColor, FolderId, FolderRole, FolderRow, TreeFolder, folder_rows,
    shown_folders,
};
use clove_store::Folder;
use clove_sync::SyncState;
use gpui_kit::{Context, SharedString};

use super::Shell;
use crate::{
    strings,
    views::{
        inbox::{FolderPlace, Place, folder_glyph, folder_label},
        shell::Page,
    },
};

/// Which line, the same after the next read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::views) enum RowKey {
    Address(AccountId),
    Folder(AccountId, String),
    /// What stands in place of the folders of an address.
    Note(AccountId),
    /// The line that makes a new folder.
    New(AccountId),
    /// A folder at the top of the panel.
    Favorite(FolderId),
}

/// What a click or Enter on a line leads to.
#[derive(Clone)]
pub(in crate::views) enum Target {
    Address(AccountId),
    Folder(FolderPlace),
    Drafts(AccountId),
    /// A level that only holds folders.
    Toggle,
    NewFolder(AccountId),
    Nothing,
}

/// What a line shows besides its words.
#[derive(Clone)]
pub(super) enum Sign {
    /// The mark of an address, with whether its login expired and where it stands.
    Address(Account, bool, usize),
    /// A glyph in the color of the address the folder belongs to.
    Folder(&'static str, AddressColor),
    New,
    None,
}

/// One line.
#[derive(Clone)]
pub(in crate::views) struct Line {
    pub(super) key: RowKey,
    /// Tells the entries apart: of the address or folder, or one made from the path of a
    /// level that is no folder.
    pub(super) number: u64,
    pub(super) target: Target,
    pub(super) sign: Sign,
    pub(super) label: SharedString,
    /// The address itself, if it goes by another name.
    pub(super) detail: Option<SharedString>,
    pub(super) count: usize,
    pub(super) depth: u8,
    /// Whether what is below shows, `None` if there is nothing below.
    pub(super) open: Option<bool>,
    pub(super) current: bool,
    /// The folder of the store it stands for, of this address.
    pub(super) folder: Option<(AccountId, FolderId)>,
    /// For a folder: the list of those beside it, and where it stands there.
    pub(super) beside: Option<(u64, usize)>,
    /// Where mails go that are dropped on it.
    pub(super) takes: Option<(AccountId, FolderId)>,
}

impl Shell {
    /// The lines of the list, without folders in a folded panel.
    pub(in crate::views) fn lines(&self, narrow: bool, cx: &Context<Self>) -> Vec<Line> {
        let mut lines = Vec::new();
        for (at, account) in self.book.accounts().iter().enumerate() {
            let open = self.tree.open_addresses.contains(&account.id) && !narrow;
            lines.push(self.address_line(account, at, open, cx));
            let folding = self.tree.folding(&RowKey::Address(account.id)) && !narrow;
            if open || folding {
                self.folder_lines(account, &mut lines, cx);
            }
        }
        lines
    }

    fn address_line(&self, account: &Account, at: usize, open: bool, cx: &Context<Self>) -> Line {
        let (id, settings) = (account.id, &account.settings);
        let address = settings.address.as_str();
        let expired = self.book.expired().any(|a| a.id == id);
        let folders = self.inbox.read(cx);
        let folders = folders.folders(id).iter();
        let mut inbox = folders.filter(|folder| folder.role == Some(FolderRole::Inbox));
        Line {
            folder: None,
            beside: None,
            takes: inbox.next().map(|folder| (id, folder.id)),
            key: RowKey::Address(id),
            number: number(id.0),
            target: Target::Address(id),
            sign: Sign::Address(account.clone(), expired, at),
            label: settings.name.clone().into(),
            detail: (settings.name != address).then(|| address.to_owned().into()),
            count: self.inbox.read(cx).unread(id),
            depth: 0,
            open: Some(open),
            // Opened, the inbox below it is the one that is marked.
            current: !open && self.lists(&Place::Address(id), cx),
        }
    }

    fn folder_lines(&self, of: &Account, lines: &mut Vec<Line>, cx: &Context<Self>) {
        let (account, color) = (of.id, of.settings.color);
        let inbox = self.inbox.read(cx);
        let folders = inbox.folders(account);
        if folders.is_empty() {
            lines.push(self.note_line(account));
            return;
        }
        let tree: Vec<TreeFolder> = folders
            .iter()
            .map(|folder| tree_folder(folder, inbox.folder_unread(folder.id)))
            .collect();
        let open = self.tree.open_folders.iter();
        let open = open.filter(|(of, _)| *of == account);
        let mut open: HashSet<String> = open.map(|(_, path)| path.clone()).collect();
        // A folder that folds away lists what is below until it is gone.
        if let Some(moving) = &self.tree.moving
            && let RowKey::Folder(of, path) = &moving.key
            && moving.closing
            && *of == account
        {
            open.insert(path.clone());
        }
        let rows = folder_rows(&shown_folders(&tree), &open).into_iter();
        // How many of each level were listed already.
        let mut listed: HashMap<u64, usize> = HashMap::new();
        for row in rows {
            let movable = row.id.is_some();
            // Folders with a use stand at the top, however deep their names are.
            let above = row.path.rsplit_once('\n').filter(|_| row.depth > 0);
            let above = above.map_or("", |(above, _)| above);
            let list = level_number(account, above);
            let at = listed.entry(list).or_default();
            let mut line = self.folder_line(account, color, row, cx);
            if self.tree.folding(&line.key) {
                line.open = Some(false);
            }
            line.beside = movable.then_some((list, *at));
            *at += 1;
            lines.push(line);
        }
        lines.push(Line {
            key: RowKey::New(account),
            number: number(account.0),
            target: Target::NewFolder(account),
            sign: Sign::New,
            label: strings::NEW_FOLDER.into(),
            detail: None,
            count: 0,
            depth: 1,
            open: None,
            current: false,
            folder: None,
            beside: None,
            takes: None,
        });
    }

    pub(super) fn folder_line(
        &self,
        account: AccountId,
        color: AddressColor,
        row: FolderRow,
        cx: &Context<Self>,
    ) -> Line {
        let drafts = row.role == Some(FolderRole::Drafts);
        let place = row.id.map(|id| FolderPlace {
            account,
            id,
            role: row.role,
            name: row.label.clone(),
        });
        let (target, current) = match (row.role, place) {
            (Some(FolderRole::Inbox), _) => (
                Target::Address(account),
                self.lists(&Place::Address(account), cx),
            ),
            (Some(FolderRole::Drafts), _) => (Target::Drafts(account), self.shows_drafts(account)),
            (_, Some(place)) => {
                let current = self.lists(&Place::Folder(place.clone()), cx);
                (Target::Folder(place), current)
            }
            (_, None) => (Target::Toggle, false),
        };
        Line {
            beside: None,
            folder: row.id.map(|id| (account, id)),
            takes: row.id.filter(|_| !drafts).map(|id| (account, id)),
            number: row
                .id
                .map_or_else(|| level_number(account, &row.path), |id| number(id.0)),
            key: RowKey::Folder(account, row.path),
            target,
            sign: Sign::Folder(folder_glyph(row.role), color),
            label: folder_label(row.role, &row.label),
            detail: None,
            count: if drafts {
                self.drafts_of_account(account, cx)
            } else {
                row.unread
            },
            depth: row.depth + 1,
            open: row.open,
            current,
        }
    }

    /// What is said of an address that has no folders yet.
    pub(in crate::views) fn folders_note(&self, account: AccountId) -> strings::Text {
        match self.book.state(account) {
            Some(SyncState::Failed(_)) => strings::FOLDERS_FAILED,
            Some(SyncState::UpToDate { .. } | SyncState::Refused(_) | SyncState::Full) => {
                strings::NO_FOLDERS
            }
            _ => strings::FOLDERS_LOADING,
        }
    }

    /// What stands below an address that has no folders yet.
    fn note_line(&self, account: AccountId) -> Line {
        let label = self.folders_note(account);
        Line {
            key: RowKey::Note(account),
            number: number(account.0),
            target: Target::Nothing,
            sign: Sign::None,
            label: label.into(),
            detail: None,
            count: 0,
            depth: 1,
            open: None,
            current: false,
            folder: None,
            beside: None,
            takes: None,
        }
    }

    fn shows_drafts(&self, account: AccountId) -> bool {
        !self.composing() && self.page == Page::Drafts && self.drafts_of == Some(account)
    }
}

/// A folder of the store as the tree is built from it, with this many unread mails.
pub(in crate::views) fn tree_folder(folder: &Folder, unread: usize) -> TreeFolder {
    TreeFolder {
        id: folder.id,
        name: folder.name.clone(),
        delimiter: folder.delimiter.clone(),
        role: folder.role,
        selectable: folder.selectable,
        unread,
        hidden: folder.hidden,
        place: folder.place,
    }
}

fn number(id: i64) -> u64 {
    u64::try_from(id).unwrap_or_default()
}

/// Far from the numbers of the folders, which count up from one.
fn level_number(account: AccountId, path: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    (account.0, path).hash(&mut hasher);
    hasher.finish() | 1 << 63
}
