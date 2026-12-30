//! The names of folders the user makes or renames, and finding a folder by typing.

use super::{decode_folder_name, encode_folder_name};

/// The longest name of one level, in letters. Providers cut or refuse far longer ones.
const LONGEST: usize = 100;

/// A folder that is there already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownFolder<'a> {
    /// The name as the server writes it.
    pub name: &'a str,
    /// What separates its levels.
    pub delimiter: Option<&'a str>,
}

/// Why a typed name cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderNameError {
    /// Nothing was typed.
    Empty,
    /// It is longer than servers take.
    TooLong,
    /// It holds what separates levels, or a sign that commands read as something else.
    Forbidden,
    /// A folder of that name is there.
    Taken,
}

fn delimiter<'a>(parent: Option<KnownFolder<'a>>, there: &[KnownFolder<'a>]) -> &'a str {
    let of = |folder: &KnownFolder<'a>| folder.delimiter.filter(|by| !by.is_empty());
    let known = parent.as_ref().and_then(of);
    known.or_else(|| there.iter().find_map(of)).unwrap_or("/")
}

/// Where the server keeps every folder below the inbox, the start of a top one.
fn namespace(there: &[KnownFolder<'_>], by: &str) -> String {
    let below = |name: &str| {
        let top = name.split_once(by).map(|(top, _)| top);
        top.filter(|top| top.eq_ignore_ascii_case("INBOX"))
            .map(|top| format!("{top}{by}"))
    };
    let others = there
        .iter()
        .any(|folder| below(folder.name).is_none() && !folder.name.eq_ignore_ascii_case("INBOX"));
    let found = there.iter().find_map(|folder| below(folder.name));
    found.filter(|_| !others).unwrap_or_default()
}

fn level(typed: &str, by: &str) -> Result<String, FolderNameError> {
    let name = typed.trim();
    if name.is_empty() {
        return Err(FolderNameError::Empty);
    }
    if name.chars().count() > LONGEST {
        return Err(FolderNameError::TooLong);
    }
    let forbidden = |letter: char| letter.is_control() || matches!(letter, '%' | '*');
    if name.contains(by) || name.chars().any(forbidden) {
        return Err(FolderNameError::Forbidden);
    }
    Ok(encode_folder_name(name))
}

/// The path, if no folder but `own` has it, whatever the case of its letters.
fn free(
    path: String,
    there: &[KnownFolder<'_>],
    own: Option<&str>,
) -> Result<String, FolderNameError> {
    let read = |name: &str| decode_folder_name(name).to_lowercase();
    let wanted = read(&path);
    let taken = wanted == "inbox"
        || there
            .iter()
            .any(|folder| Some(folder.name) != own && read(folder.name) == wanted);
    if taken {
        Err(FolderNameError::Taken)
    } else {
        Ok(path)
    }
}

/// The name, as the server takes it, of a new folder called `typed` below `parent`, or at
/// the top without one.
///
/// # Errors
///
/// If the typed name cannot be used.
pub fn new_folder_path(
    typed: &str,
    parent: Option<KnownFolder<'_>>,
    there: &[KnownFolder<'_>],
) -> Result<String, FolderNameError> {
    let by = delimiter(parent, there);
    let start = match parent {
        Some(parent) => format!("{}{by}", parent.name),
        None => namespace(there, by),
    };
    free(format!("{start}{}", level(typed, by)?), there, None)
}

/// The new name of `folder` once its last level is called `typed`.
///
/// # Errors
///
/// If the typed name cannot be used.
pub fn renamed_folder_path(
    typed: &str,
    folder: KnownFolder<'_>,
    there: &[KnownFolder<'_>],
) -> Result<String, FolderNameError> {
    let by = delimiter(Some(folder), there);
    let start = folder.name.rfind(by).map_or(0, |at| at + by.len());
    let path = format!("{}{}", &folder.name[..start], level(typed, by)?);
    free(path, there, Some(folder.name))
}

/// Which of `labels` hold every typed word, by their place. Those whose name starts with
/// what was typed come first.
#[must_use]
pub fn matching_folders(typed: &str, labels: &[&str]) -> Vec<usize> {
    let typed = typed.trim().to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    let mut found: Vec<(bool, usize)> = labels
        .iter()
        .enumerate()
        .filter_map(|(at, label)| {
            let label = label.to_lowercase();
            words
                .iter()
                .all(|word| label.contains(word))
                .then(|| (!label.starts_with(&typed), at))
        })
        .collect();
    found.sort_unstable();
    found.into_iter().map(|(_, at)| at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(name: &str) -> KnownFolder<'_> {
        KnownFolder {
            name,
            delimiter: Some("."),
        }
    }

    #[test]
    fn a_new_folder_is_written_as_the_server_takes_it() {
        let there = [known("INBOX"), known("Archiv")];

        assert_eq!(
            new_folder_path(" Entwürfe alt ", None, &there),
            Ok("Entw&APw-rfe alt".to_owned())
        );
        assert_eq!(
            new_folder_path("2026", Some(there[1]), &there),
            Ok("Archiv.2026".to_owned())
        );
    }

    #[test]
    fn a_top_folder_stands_below_the_inbox_where_all_of_them_do() {
        let there = [known("INBOX"), known("INBOX.Trash")];

        assert_eq!(
            new_folder_path("Reisen", None, &there),
            Ok("INBOX.Reisen".to_owned())
        );
    }

    #[test]
    fn names_that_cannot_be_used_are_refused() {
        let there = [known("INBOX"), known("Gel&APY-scht")];
        let long = "a".repeat(LONGEST + 1);
        for (typed, why) in [
            ("  ", FolderNameError::Empty),
            (long.as_str(), FolderNameError::TooLong),
            ("a.b", FolderNameError::Forbidden),
            ("a\r\nx", FolderNameError::Forbidden),
            ("a*", FolderNameError::Forbidden),
            ("gelöscht", FolderNameError::Taken),
            ("Inbox", FolderNameError::Taken),
        ] {
            assert_eq!(new_folder_path(typed, None, &there), Err(why), "{typed:?}");
        }
    }

    #[test]
    fn renaming_changes_the_last_level_and_may_change_its_case() {
        let there = [known("Reisen"), known("Reisen.Italien")];

        assert_eq!(
            renamed_folder_path("italien", there[1], &there),
            Ok("Reisen.italien".to_owned())
        );
        assert_eq!(
            renamed_folder_path("Urlaub", there[0], &there),
            Ok("Urlaub".to_owned())
        );
    }

    #[test]
    fn typing_finds_folders_by_words_and_puts_beginnings_first() {
        let labels = ["Archiv", "Reisen", "Privat / Reisen", "Rechnungen"];

        assert_eq!(matching_folders("rei", &labels), [1, 2]);
        assert_eq!(matching_folders("reisen priv", &labels), [2]);
        assert_eq!(matching_folders("", &labels), [0, 1, 2, 3]);
    }
}
