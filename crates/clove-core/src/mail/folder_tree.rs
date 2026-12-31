//! The folders of an address as they stand in the side panel: the ones with a use first,
//! then the user's own as a tree.

use std::{
    collections::{BTreeMap, HashSet},
    hash::BuildHasher,
};

use super::{FolderId, FolderRole, decode_folder_name};

/// The order of the folders with a use.
const STANDARD: [FolderRole; 6] = [
    FolderRole::Inbox,
    FolderRole::Drafts,
    FolderRole::Sent,
    FolderRole::Archive,
    FolderRole::Spam,
    FolderRole::Trash,
];

/// A folder as the tree is built from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeFolder {
    /// Which one.
    pub id: FolderId,
    /// The name as the server writes it.
    pub name: String,
    /// What separates the levels of the name.
    pub delimiter: Option<String>,
    /// What it is for.
    pub role: Option<FolderRole>,
    /// Whether it can hold mails.
    pub selectable: bool,
    /// How many of its mails are unread.
    pub unread: usize,
}

/// One line of the tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRow {
    /// The folder, `None` for a level that only holds others.
    pub id: Option<FolderId>,
    /// What keeps it open or closed, the same after the next sync.
    pub path: String,
    /// The last level of the name as a person reads it. Not cleaned yet.
    pub label: String,
    /// What it is for.
    pub role: Option<FolderRole>,
    /// How many levels it is set in.
    pub depth: u8,
    /// Whether what is below it shows, `None` if there is nothing below.
    pub open: Option<bool>,
    /// Unread mails, with those of the folders that are closed away below it.
    pub unread: usize,
}

/// The levels of a name, each to sort by and as it is written.
type Levels = Vec<(String, String)>;

/// A name as it is sorted: an umlaut stands with its letter, not behind the z.
fn sorted_as(name: &str) -> String {
    let lower = name.to_lowercase();
    let plain = lower
        .replace('ä', "a")
        .replace('ö', "o")
        .replace('ü', "u")
        .replace('ß', "ss");
    // Of two that only differ there, the one without comes first.
    format!("{plain}\u{1}{lower}")
}

/// The levels of the name of a folder. The inbox holds no folders here: where all of them
/// live below it, they stand beside it.
fn levels(folder: &TreeFolder) -> Levels {
    let parts: Vec<&str> = match folder.delimiter.as_deref() {
        Some(by) if !by.is_empty() => folder.name.split(by).filter(|p| !p.is_empty()).collect(),
        _ => vec![&folder.name],
    };
    let below_inbox = parts.len() > 1 && parts[0].eq_ignore_ascii_case("INBOX");
    let parts = &parts[usize::from(below_inbox)..];
    let level = |part: &&str| (sorted_as(&decode_folder_name(part)), (*part).to_owned());
    parts.iter().map(level).collect()
}

fn path(levels: &[(String, String)]) -> String {
    let raw: Vec<&str> = levels.iter().map(|(_, raw)| raw.as_str()).collect();
    raw.join("\n")
}

/// A folder of the tree with its levels; `None` for a level without a folder of its own.
type Tree<'a> = BTreeMap<Levels, Option<&'a TreeFolder>>;

/// The user's own folders with every level above them, up to a folder with a use.
fn own_tree<'a>(folders: &'a [TreeFolder], roles: &[Levels]) -> Tree<'a> {
    let mut tree = Tree::new();
    for folder in folders.iter().filter(|f| f.role.is_none()) {
        let levels = levels(folder);
        let above = (1..levels.len())
            .rev()
            .map(|end| &levels[..end])
            .take_while(|above| !roles.iter().any(|role| role == above));
        for above in above {
            tree.entry(above.to_vec()).or_insert(None);
        }
        tree.insert(levels, Some(folder));
    }
    // A container with nothing in it can neither be opened nor show mails.
    let empty: Vec<Levels> = tree
        .iter()
        .filter(|(levels, folder)| {
            folder.is_some_and(|f| !f.selectable)
                && !tree
                    .keys()
                    .any(|k| k.len() > levels.len() && k.starts_with(levels))
        })
        .map(|(levels, _)| levels.clone())
        .collect();
    for levels in empty {
        tree.remove(&levels);
    }
    tree
}

/// Puts the folders of `tree` into `rows`: those `under` a folder, or the top ones.
fn put<S: BuildHasher>(
    rows: &mut Vec<FolderRow>,
    tree: &Tree,
    open: &HashSet<String, S>,
    under: &[(String, String)],
) {
    let children = tree
        .iter()
        .filter(|(levels, _)| levels.len() == under.len() + 1 && levels.starts_with(under));
    for (levels, folder) in children {
        let below = || {
            tree.iter()
                .filter(|(k, _)| k.len() > levels.len() && k.starts_with(levels))
        };
        let path = path(levels);
        let opened = below().next().map(|_| open.contains(&path));
        let hidden = match opened {
            Some(false) => below().filter_map(|(_, f)| *f).map(|f| f.unread).sum(),
            _ => 0,
        };
        rows.push(FolderRow {
            id: folder.filter(|f| f.selectable).map(|f| f.id),
            label: levels
                .last()
                .map_or_else(String::new, |(_, raw)| decode_folder_name(raw)),
            role: None,
            depth: u8::try_from(levels.len() - 1).unwrap_or(u8::MAX),
            open: opened,
            unread: folder.map_or(0, |f| f.unread) + hidden,
            path,
        });
        if opened == Some(true) {
            put(rows, tree, open, levels);
        }
    }
}

/// The lines of the tree of one address, with the folders in `open` opened.
#[must_use]
pub fn folder_rows<S: BuildHasher>(
    folders: &[TreeFolder],
    open: &HashSet<String, S>,
) -> Vec<FolderRow> {
    let standard: Vec<&TreeFolder> = STANDARD
        .iter()
        .filter_map(|&role| folders.iter().find(|f| f.role == Some(role)))
        .collect();
    let roles: Vec<Levels> = standard.iter().map(|f| levels(f)).collect();
    let mut tree = own_tree(folders, &roles);
    let mut rows = Vec::new();
    for (folder, levels) in standard.iter().zip(&roles) {
        let below: Vec<Levels> = tree
            .keys()
            .filter(|k| k.len() > levels.len() && k.starts_with(levels))
            .cloned()
            .collect();
        // Set in below this one, whatever the depth of its own name.
        let mut own = Tree::new();
        for key in below {
            if let Some(found) = tree.remove(&key) {
                own.insert(key, found);
            }
        }
        let path = path(levels);
        let opened = (!own.is_empty()).then(|| open.contains(&path));
        let hidden = match opened {
            Some(false) => own.values().filter_map(|f| *f).map(|f| f.unread).sum(),
            _ => 0,
        };
        rows.push(FolderRow {
            id: Some(folder.id),
            path,
            label: String::new(),
            role: folder.role,
            depth: 0,
            open: opened,
            unread: folder.unread + hidden,
        });
        if opened == Some(true) {
            let first = rows.len();
            put(&mut rows, &own, open, levels);
            let above = u8::try_from(levels.len() - 1).unwrap_or(u8::MAX);
            for row in &mut rows[first..] {
                row.depth = row.depth.saturating_sub(above);
            }
        }
    }
    put(&mut rows, &tree, open, &[]);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(id: i64, name: &str, role: Option<FolderRole>) -> TreeFolder {
        TreeFolder {
            id: FolderId(id),
            name: name.to_owned(),
            delimiter: Some("/".to_owned()),
            role,
            selectable: true,
            unread: 1,
        }
    }

    fn lines(folders: &[TreeFolder], open: &[&str]) -> Vec<(String, u8, Option<bool>, usize)> {
        let open: HashSet<String> = open.iter().map(|&path| path.to_owned()).collect();
        let rows = folder_rows(folders, &open);
        let line = |row: FolderRow| {
            let name = row.role.map_or(row.label, |role| format!("*{role:?}"));
            (name, row.depth, row.open, row.unread)
        };
        rows.into_iter().map(line).collect()
    }

    fn line(
        name: &str,
        depth: u8,
        open: Option<bool>,
        unread: usize,
    ) -> (String, u8, Option<bool>, usize) {
        (name.to_owned(), depth, open, unread)
    }

    #[test]
    fn folders_with_a_use_come_first_then_the_own_ones_by_name() {
        let folders = [
            folder(1, "zebra", None),
            folder(2, "Trash", Some(FolderRole::Trash)),
            folder(3, "INBOX", Some(FolderRole::Inbox)),
            folder(4, "&AMQ-pfel", None),
            folder(5, "Apfel", None),
        ];

        let found = lines(&folders, &[]);

        assert_eq!(
            found,
            [
                line("*Inbox", 0, None, 1),
                line("*Trash", 0, None, 1),
                line("Apfel", 0, None, 1),
                line("Äpfel", 0, None, 1),
                line("zebra", 0, None, 1),
            ]
        );
    }

    #[test]
    fn a_closed_folder_counts_what_is_unread_below_it() {
        let folders = [
            folder(1, "Reisen", None),
            folder(2, "Reisen/Italien", None),
            folder(3, "Reisen/Italien/Verona", None),
        ];

        assert_eq!(lines(&folders, &[]), [line("Reisen", 0, Some(false), 3)]);
        assert_eq!(
            lines(&folders, &["Reisen"]),
            [
                line("Reisen", 0, Some(true), 1),
                line("Italien", 1, Some(false), 2),
            ]
        );
    }

    #[test]
    fn folders_below_the_inbox_stand_beside_it() {
        let folders = [
            folder(1, "INBOX", Some(FolderRole::Inbox)),
            folder(2, "INBOX/Sent", Some(FolderRole::Sent)),
            folder(3, "INBOX/Rechnungen", None),
            folder(4, "INBOX/Sent/2025", None),
        ];

        assert_eq!(
            lines(&folders, &["Sent"]),
            [
                line("*Inbox", 0, None, 1),
                line("*Sent", 0, Some(true), 1),
                line("2025", 1, None, 1),
                line("Rechnungen", 0, None, 1),
            ]
        );
    }

    #[test]
    fn a_level_without_a_folder_holds_the_others_and_an_empty_one_is_left_out() {
        let mut gmail = folder(1, "[Gmail]", None);
        gmail.selectable = false;
        let folders = [
            gmail,
            folder(2, "[Gmail]/Sent", Some(FolderRole::Sent)),
            folder(3, "Alt/Jahr", None),
        ];

        let rows = folder_rows(&folders, &HashSet::new());

        assert_eq!(rows.len(), 2);
        assert_eq!((rows[1].label.as_str(), rows[1].id), ("Alt", None));
    }

    #[test]
    fn two_hundred_folders_all_have_a_line() {
        let folders: Vec<_> = (0..200)
            .map(|i| folder(i, &format!("Ordner {i:03}"), None))
            .collect();

        assert_eq!(folder_rows(&folders, &HashSet::new()).len(), 200);
    }
}
