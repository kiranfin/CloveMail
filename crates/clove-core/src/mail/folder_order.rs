//! Moving a folder among those beside it. The order is only how the
//! folders are listed; the server knows none.

use super::folder_tree::{Levels, STANDARD, levels};
use super::{FolderId, TreeFolder};

/// What stands beside each other: folders with a use stand at the top, with the user's own
/// of the first level.
fn beside(folder: &TreeFolder) -> Levels {
    if folder.role.is_some() {
        return Levels::new();
    }
    let mut above = levels(folder);
    above.pop();
    above
}

/// The folders beside `id` with it, as they are listed.
#[must_use]
pub fn siblings(folders: &[TreeFolder], id: FolderId) -> Vec<FolderId> {
    let Some(of) = folders.iter().find(|folder| folder.id == id).map(beside) else {
        return Vec::new();
    };
    let mut found: Vec<&TreeFolder> = folders.iter().filter(|f| beside(f) == of).collect();
    found.sort_by_cached_key(|folder| {
        let rank = STANDARD.iter().position(|&role| folder.role == Some(role));
        let place = folder.place.unwrap_or(u32::MAX);
        (place, rank.unwrap_or(STANDARD.len()), levels(folder))
    });
    found.into_iter().map(|folder| folder.id).collect()
}

/// `order` with `from` where `to` stands. `None` if they do not stand beside each other.
#[must_use]
pub fn moved(mut order: Vec<FolderId>, from: FolderId, to: FolderId) -> Option<Vec<FolderId>> {
    let at = |id| order.iter().position(|&one| one == id);
    let (from, to) = (at(from)?, at(to)?);
    let one = order.remove(from);
    order.insert(to, one);
    Some(order)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::mail::{FolderRole, folder_rows};

    fn folder(id: i64, name: &str, place: Option<u32>) -> TreeFolder {
        TreeFolder {
            id: FolderId(id),
            name: name.to_owned(),
            delimiter: Some("/".to_owned()),
            role: (name == "Sent").then_some(FolderRole::Sent),
            selectable: true,
            unread: 0,
            hidden: false,
            place,
        }
    }

    fn ids(ids: &[i64]) -> Vec<FolderId> {
        ids.iter().map(|&id| FolderId(id)).collect()
    }

    #[test]
    fn folders_of_the_same_level_stand_beside_each_other() {
        let folders = [
            folder(1, "A", None),
            folder(2, "B", None),
            folder(3, "B/C", None),
            folder(4, "Sent", None),
        ];

        assert_eq!(siblings(&folders, FolderId(2)), ids(&[4, 1, 2]));
        assert_eq!(siblings(&folders, FolderId(3)), ids(&[3]));
        assert_eq!(siblings(&folders, FolderId(4)), ids(&[4, 1, 2]));
    }

    #[test]
    fn folders_with_a_place_come_first_and_the_rest_by_name() {
        let folders = [
            folder(1, "A", None),
            folder(2, "B", Some(2)),
            folder(3, "C", Some(1)),
            folder(4, "D", None),
        ];

        let rows = folder_rows(&folders, &HashSet::new());

        let names: Vec<_> = rows.into_iter().map(|row| row.label).collect();
        assert_eq!(names, ["C", "B", "A", "D"]);
        assert_eq!(siblings(&folders, FolderId(1)), ids(&[3, 2, 1, 4]));
    }

    #[test]
    fn a_folder_with_a_use_can_be_put_between_the_others() {
        let folders = [
            folder(1, "A", Some(1)),
            folder(2, "Sent", Some(2)),
            folder(3, "B", Some(3)),
        ];

        let rows = folder_rows(&folders, &HashSet::new());

        let found: Vec<_> = rows.into_iter().map(|row| row.id).collect();
        assert_eq!(found, [1, 2, 3].map(|id| Some(FolderId(id))));
    }

    #[test]
    fn a_folder_moves_to_where_another_stands() {
        assert_eq!(
            moved(ids(&[1, 2, 3]), FolderId(3), FolderId(1)),
            Some(ids(&[3, 1, 2]))
        );
        assert_eq!(moved(ids(&[1, 2]), FolderId(1), FolderId(9)), None);
    }
}
