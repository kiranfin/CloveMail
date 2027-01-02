//! What is said about fetching the mail of an address.

use clove_sync::{SyncError, SyncState};

use clove_ui::strings;

use crate::trouble::connect_text;

fn failed(error: SyncError) -> String {
    match error {
        // Nothing tries again until the address is saved anew.
        SyncError::Connect(error) if error.needs_user() => connect_text(error).into(),
        SyncError::Connect(error) => {
            format!("{} {}", connect_text(error), strings::TRYING_AGAIN)
        }
        SyncError::Database | SyncError::Unwritable => strings::SYNC_DATABASE.into(),
        SyncError::DiskFull => strings::DISK_FULL.into(),
        SyncError::NoPassword => strings::NO_SAVED_PASSWORD.into(),
        SyncError::Gone => strings::MAIL_GONE.into(),
    }
}

/// The state of one address in a few words, `None` before anything was heard of it.
#[must_use]
pub fn sync_status(state: Option<SyncState>) -> String {
    match state {
        // The book never keeps news about folders.
        None | Some(SyncState::FoldersChanged) => strings::WAITING.into(),
        Some(SyncState::Connecting) => strings::CONNECTING.into(),
        Some(SyncState::Fetching { done, total }) => {
            format!("{}, {done} {} {total}", strings::FETCHING, strings::OF)
        }
        Some(SyncState::UpToDate { mails: 0 }) => strings::NO_MAILS.into(),
        Some(SyncState::UpToDate { mails: 1 }) => strings::ONE_MAIL.into(),
        Some(SyncState::UpToDate { mails }) => format!("{mails} {}", strings::MAILS),
        Some(SyncState::Refused(_)) => strings::CHANGE_REFUSED.into(),
        Some(SyncState::Full) => strings::MAILBOX_FULL.into(),
        Some(SyncState::Failed(error)) => failed(error),
    }
}

#[cfg(test)]
mod tests {
    use clove_sync::ConnectError;

    use super::*;

    #[test]
    fn progress_and_counts_are_said_in_words() {
        let fetching = SyncState::Fetching {
            done: 200,
            total: 900,
        };

        assert_eq!(sync_status(Some(fetching)), "lädt Mails, 200 von 900");
        let one = SyncState::UpToDate { mails: 1 };
        assert_eq!(sync_status(Some(one)), "1 Mail");
    }

    #[test]
    fn a_full_mailbox_and_a_full_disk_are_named() {
        let mailbox = sync_status(Some(SyncState::Full));
        let disk = sync_status(Some(SyncState::Failed(SyncError::DiskFull)));

        assert!(mailbox.contains("Postfach ist voll"), "{mailbox}");
        assert!(disk.contains("Festplatte ist voll"), "{disk}");
    }

    #[test]
    fn only_what_is_tried_again_says_so() {
        let lost = sync_status(Some(SyncState::Failed(ConnectError::Lost.into())));
        let rejected = sync_status(Some(SyncState::Failed(ConnectError::Rejected.into())));

        assert!(lost.contains("versucht es wieder"), "{lost}");
        assert!(!rejected.contains("versucht es wieder"), "{rejected}");
    }
}
