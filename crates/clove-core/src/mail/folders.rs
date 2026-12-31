//! Which folder of a server is used for what. Servers name them differently, and only some
//! say which is which.

use super::{FolderRole, decode_folder_name};

/// What a server says a folder is for (RFC 6154).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecialUse {
    /// Deleted mails.
    Trash,
    /// Mails put away.
    Archive,
    /// Every mail, which is where Gmail puts mails away to.
    All,
    /// Sent mails.
    Sent,
    /// Mails still being written.
    Drafts,
    /// Mails nobody wants.
    Junk,
    /// A view of mails that live in other folders, such as the starred or important ones.
    View,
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
    /// Whether it can hold mails. Some are only there to hold other folders.
    pub selectable: bool,
}

impl ServerFolder {
    fn last_level(&self) -> &str {
        match self.delimiter.as_deref() {
            Some(by) if !by.is_empty() => self.name.rsplit(by).next().unwrap_or(&self.name),
            _ => &self.name,
        }
    }

    /// Whether its mails are only those of other folders. Showing them would list every
    /// mail twice.
    #[must_use]
    pub fn repeats_others(&self) -> bool {
        matches!(self.special, Some(SpecialUse::All | SpecialUse::View))
    }
}

/// Usual names in English and German, the best first.
const TRASH: &[&str] = &[
    "trash",
    "papierkorb",
    "gelöscht",
    "gelöschte elemente",
    "gelöschte objekte",
    "deleted messages",
    "deleted items",
    "deleted",
];
const ARCHIVE: &[&str] = &["archive", "archiv", "archives"];
const SENT: &[&str] = &[
    "sent",
    "gesendet",
    "sent messages",
    "sent items",
    "gesendete objekte",
    "gesendete elemente",
];
const DRAFTS: &[&str] = &["drafts", "entwürfe", "entwurf", "draft"];
const SPAM: &[&str] = &[
    "junk",
    "spam",
    "spamverdacht",
    "junk-e-mail",
    "junk e-mail",
    "junk email",
    "bulk mail",
];

const INBOX: &[&str] = &["inbox", "eingang", "posteingang"];

/// What a folder for `role` is usually called in English and German, in small letters.
pub(crate) const fn usual_folder_names(role: FolderRole) -> &'static [&'static str] {
    match role {
        FolderRole::Inbox => INBOX,
        FolderRole::Trash => TRASH,
        FolderRole::Archive => ARCHIVE,
        FolderRole::Sent => SENT,
        FolderRole::Drafts => DRAFTS,
        FolderRole::Spam => SPAM,
    }
}

/// The folder of `folders` that takes mails for `role`: the one the server marks for it,
/// otherwise one with a usual name. `None` if there is none, and for the inbox.
#[must_use]
pub fn folder_for(role: FolderRole, folders: &[ServerFolder]) -> Option<&str> {
    let marks: &[SpecialUse] = match role {
        FolderRole::Inbox => return None,
        FolderRole::Trash => &[SpecialUse::Trash],
        FolderRole::Archive => &[SpecialUse::Archive, SpecialUse::All],
        FolderRole::Sent => &[SpecialUse::Sent],
        FolderRole::Drafts => &[SpecialUse::Drafts],
        FolderRole::Spam => &[SpecialUse::Junk],
    };
    let usual = usual_folder_names(role);
    let open = || folders.iter().filter(|folder| folder.selectable);
    let marked = marks
        .iter()
        .find_map(|&mark| open().find(|folder| folder.special == Some(mark)));
    let named = || {
        usual.iter().find_map(|&name| {
            open().find(|folder| decode_folder_name(folder.last_level()).to_lowercase() == name)
        })
    };
    marked.or_else(named).map(|folder| folder.name.as_str())
}

/// What each of `folders` is for, in their order; `None` for the user's own. No use is given
/// twice.
#[must_use]
pub fn folder_roles(folders: &[ServerFolder]) -> Vec<Option<FolderRole>> {
    let uses = [
        FolderRole::Trash,
        FolderRole::Archive,
        FolderRole::Sent,
        FolderRole::Drafts,
        FolderRole::Spam,
    ];
    let taken = uses.map(|role| (folder_for(role, folders), role));
    let role_of = |folder: &ServerFolder| {
        if folder.name.eq_ignore_ascii_case("INBOX") {
            return Some(FolderRole::Inbox);
        }
        let mut found = taken.iter();
        let found = found.find(|(name, _)| *name == Some(folder.name.as_str()));
        found.map(|&(_, role)| role)
    };
    folders.iter().map(role_of).collect()
}

/// The name to make the folder for `role` under. Where every folder lives below the inbox,
/// it has to as well.
#[must_use]
pub fn new_folder_name(role: FolderRole, folders: &[ServerFolder]) -> String {
    let name = match role {
        FolderRole::Inbox => "INBOX",
        FolderRole::Trash => "Trash",
        FolderRole::Archive => "Archive",
        FolderRole::Sent => "Sent",
        FolderRole::Drafts => "Drafts",
        FolderRole::Spam => "Junk",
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
            selectable: true,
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
    fn sent_mails_and_drafts_have_their_folders() {
        let folders = [
            folder("Entw&APw-rfe", None),
            folder("Gesendet", None),
            folder("[Gmail]/Out", Some(SpecialUse::Sent)),
        ];

        assert_eq!(folder_for(FolderRole::Sent, &folders), Some("[Gmail]/Out"));
        assert_eq!(
            folder_for(FolderRole::Drafts, &folders),
            Some("Entw&APw-rfe")
        );
        assert_eq!(new_folder_name(FolderRole::Sent, &[]), "Sent");
    }

    #[test]
    fn a_missing_folder_is_made_where_the_others_are() {
        let flat = [folder("Old", None)];
        let below = [folder("INBOX/Old", None)];

        assert_eq!(folder_for(FolderRole::Trash, &flat), None);
        assert_eq!(new_folder_name(FolderRole::Trash, &flat), "Trash");
        assert_eq!(
            new_folder_name(FolderRole::Archive, &below),
            "INBOX/Archive"
        );
    }

    #[test]
    fn every_folder_learns_its_use_and_none_is_used_twice() {
        let mut container = folder("Spam", None);
        container.selectable = false;
        let folders = [
            folder("Inbox", None),
            container,
            folder("Junk-E-Mail", None),
            folder("Trash", None),
            folder("Old/Trash", None),
            folder("Gel&APY-schte Elemente", None),
            folder("Rechnungen", None),
        ];

        let roles = folder_roles(&folders);

        let (inbox, spam, trash) = (FolderRole::Inbox, FolderRole::Spam, FolderRole::Trash);
        assert_eq!(
            roles,
            [Some(inbox), None, Some(spam), Some(trash), None, None, None]
        );
    }
}
