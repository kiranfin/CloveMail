//! Which folder of a server takes the mails that are moved away. Servers name them
//! differently, and only some say which is which.

use super::FolderRole;

/// What a server says a folder is for (RFC 6154).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialUse {
    /// Deleted mails.
    Trash,
    /// Mails put away.
    Archive,
    /// Every mail, which is where Gmail puts mails away to.
    All,
}

/// A folder as the server lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerFolder {
    /// The name as the server writes it.
    pub name: String,
    /// What separates the levels of a name.
    pub delimiter: Option<String>,
    /// What the server says it is for.
    pub special: Option<SpecialUse>,
}

impl ServerFolder {
    fn last_level(&self) -> &str {
        match self.delimiter.as_deref() {
            Some(by) if !by.is_empty() => self.name.rsplit(by).next().unwrap_or(&self.name),
            _ => &self.name,
        }
    }
}

/// Usual names, the best first. `Gel&APY-scht` is "Gelöscht" as IMAP writes it.
const TRASH: &[&str] = &[
    "trash",
    "papierkorb",
    "gel&apy-scht",
    "deleted messages",
    "deleted items",
    "deleted",
];
const ARCHIVE: &[&str] = &["archive", "archiv", "archives"];

/// The folder of `folders` that takes mails for `role`: the one the server marks for it,
/// otherwise one with a usual name. `None` if there is none, and for the inbox.
#[must_use]
pub fn folder_for(role: FolderRole, folders: &[ServerFolder]) -> Option<&str> {
    let (marks, usual): (&[SpecialUse], _) = match role {
        FolderRole::Inbox => return None,
        FolderRole::Trash => (&[SpecialUse::Trash], TRASH),
        FolderRole::Archive => (&[SpecialUse::Archive, SpecialUse::All], ARCHIVE),
    };
    let marked = marks.iter().find_map(|&mark| {
        let mut all = folders.iter();
        all.find(|folder| folder.special == Some(mark))
    });
    let named = || {
        usual.iter().find_map(|name| {
            let mut all = folders.iter();
            all.find(|folder| folder.last_level().eq_ignore_ascii_case(name))
        })
    };
    marked.or_else(named).map(|folder| folder.name.as_str())
}

/// The name to make the folder for `role` under. Where every folder lives below the inbox,
/// it has to as well.
#[must_use]
pub fn new_folder_name(role: FolderRole, folders: &[ServerFolder]) -> String {
    let name = match role {
        FolderRole::Inbox => "INBOX",
        FolderRole::Trash => "Trash",
        FolderRole::Archive => "Archive",
    };
    let below = folders.iter().find_map(|folder| {
        let by = folder.delimiter.as_deref()?;
        let top = folder.name.split_once(by)?.0;
        top.eq_ignore_ascii_case("INBOX")
            .then(|| format!("{top}{by}{name}"))
    });
    below.unwrap_or_else(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str, special: Option<SpecialUse>) -> ServerFolder {
        ServerFolder {
            name: name.to_owned(),
            delimiter: Some("/".to_owned()),
            special,
        }
    }

    #[test]
    fn the_mark_of_the_server_wins_over_a_name() {
        let folders = [
            folder("Trash", None),
            folder("Bin", Some(SpecialUse::Trash)),
            folder("[Gmail]/All Mail", Some(SpecialUse::All)),
        ];

        assert_eq!(folder_for(FolderRole::Trash, &folders), Some("Bin"));
        assert_eq!(
            folder_for(FolderRole::Archive, &folders),
            Some("[Gmail]/All Mail")
        );
    }

    #[test]
    fn a_usual_name_is_found_below_other_folders_too() {
        let folders = [folder("INBOX/Gel&APY-scht", None), folder("Archiv", None)];

        assert_eq!(
            folder_for(FolderRole::Trash, &folders),
            Some("INBOX/Gel&APY-scht")
        );
        assert_eq!(folder_for(FolderRole::Archive, &folders), Some("Archiv"));
        assert_eq!(folder_for(FolderRole::Inbox, &folders), None);
    }

    #[test]
    fn a_missing_folder_is_made_where_the_others_are() {
        let flat = [folder("Sent", None)];
        let below = [folder("INBOX/Sent", None)];

        assert_eq!(folder_for(FolderRole::Trash, &flat), None);
        assert_eq!(new_folder_name(FolderRole::Trash, &flat), "Trash");
        assert_eq!(
            new_folder_name(FolderRole::Archive, &below),
            "INBOX/Archive"
        );
    }
}
