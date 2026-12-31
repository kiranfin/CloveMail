//! Which folders a typed folder name means.

use crate::mail::{FolderRole, decode_folder_name, usual_folder_names};

/// Whether `typed` means this folder: its own name begins like it, or it has a use whose
/// English or German name does. `name` is written as the server does.
#[must_use]
pub fn folder_matches(
    typed: &str,
    name: &str,
    delimiter: Option<&str>,
    role: Option<FolderRole>,
) -> bool {
    let typed = typed.trim().to_lowercase();
    if typed.is_empty() {
        return false;
    }
    let level = match delimiter {
        Some(by) if !by.is_empty() => name.rsplit(by).next().unwrap_or(name),
        _ => name,
    };
    let own = decode_folder_name(level).to_lowercase();
    let usual = role.map_or(&[][..], usual_folder_names);
    own.starts_with(&typed) || usual.iter().any(|usual| usual.starts_with(&typed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_level_of_a_name_counts_umlauts_included() {
        let matches = |typed| folder_matches(typed, "Reisen/B&APw-cher", Some("/"), None);

        assert!(matches("büch"));
        assert!(matches("Bücher"));
        assert!(!matches("reisen"));
        assert!(!matches(""));
    }

    #[test]
    fn a_standard_folder_is_found_by_its_usual_names_too() {
        let inbox = Some(FolderRole::Inbox);
        let sent = Some(FolderRole::Sent);

        assert!(folder_matches("eingang", "INBOX", None, inbox));
        assert!(folder_matches("inbox", "INBOX", None, inbox));
        assert!(folder_matches("gesendet", "Sent", None, sent));
        assert!(!folder_matches("gesendet", "INBOX", None, inbox));
    }
}
