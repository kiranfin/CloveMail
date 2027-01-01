//! Which folders the side panel shows, and the whole tree with everything open. Hiding is
//! only about looks: sync, rules, search and moving still know every folder.

use std::collections::HashSet;

use super::folder_tree::{Levels, levels};
use super::{FolderRole, FolderRow, TreeFolder, folder_rows};

/// The folders without the hidden ones and the user's own below them. A folder with a use
/// stays unless it is hidden itself, and the inbox stays always.
#[must_use]
pub fn shown_folders(folders: &[TreeFolder]) -> Vec<TreeFolder> {
    let hidden = |folder: &&TreeFolder| folder.hidden && folder.role != Some(FolderRole::Inbox);
    let gone: Vec<Levels> = folders.iter().filter(hidden).map(levels).collect();
    let stays = |folder: &&TreeFolder| {
        if hidden(folder) {
            return false;
        }
        let own = levels(folder);
        let below = |above: &Levels| own.len() > above.len() && own.starts_with(above);
        folder.role.is_some() || !gone.iter().any(below)
    };
    folders.iter().filter(stays).cloned().collect()
}

/// Every line of the tree, with everything open.
#[must_use]
pub fn every_row(folders: &[TreeFolder]) -> Vec<FolderRow> {
    let mut open = HashSet::new();
    // Every level that opens brings more levels that can be opened.
    loop {
        let rows = folder_rows(folders, &open);
        let closed: Vec<String> = rows
            .iter()
            .filter(|row| row.open == Some(false))
            .map(|row| row.path.clone())
            .collect();
        if closed.is_empty() {
            return rows;
        }
        open.extend(closed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::FolderId;

    fn folder(name: &str, role: Option<FolderRole>, hidden: bool) -> TreeFolder {
        TreeFolder {
            id: FolderId(i64::try_from(name.len()).unwrap()),
            name: name.to_owned(),
            delimiter: Some("/".to_owned()),
            role,
            selectable: true,
            unread: 1,
            hidden,
            place: None,
        }
    }

    fn names(folders: &[TreeFolder]) -> Vec<String> {
        let shown = shown_folders(folders);
        shown.into_iter().map(|folder| folder.name).collect()
    }

    #[test]
    fn a_hidden_folder_takes_its_own_ones_along_but_none_with_a_use() {
        let folders = [
            folder("Alt", None, true),
            folder("Alt/Jahr", None, false),
            folder("Alt/Sent", Some(FolderRole::Sent), false),
            folder("Altes", None, false),
        ];

        assert_eq!(names(&folders), ["Alt/Sent", "Altes"]);
    }

    #[test]
    fn a_folder_with_a_use_can_be_hidden_but_not_the_inbox() {
        let folders = [
            folder("INBOX", Some(FolderRole::Inbox), true),
            folder("Trash", Some(FolderRole::Trash), true),
            folder("Trash/Old", None, false),
        ];

        assert_eq!(names(&folders), ["INBOX"]);
    }

    #[test]
    fn what_is_unread_in_a_hidden_folder_is_not_counted_above() {
        let folders = [
            folder("Reisen", None, false),
            folder("Reisen/Italien", None, true),
        ];

        let rows = folder_rows(&shown_folders(&folders), &HashSet::new());

        assert_eq!((rows.len(), rows[0].unread, rows[0].open), (1, 1, None));
    }

    #[test]
    fn every_row_opens_all_levels() {
        let folders = [
            folder("A", None, false),
            folder("A/B", None, false),
            folder("A/B/C", None, false),
        ];

        assert_eq!(every_row(&folders).len(), 3);
    }
}
