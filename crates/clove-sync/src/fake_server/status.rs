//! What the fake server says about a folder that is not open, and about numbered changes.

use super::Inbox;

impl Inbox {
    /// The mark of the last change of the open folder.
    pub(super) fn highest(mails: &[super::Mail]) -> u64 {
        mails.iter().map(|mail| mail.modseq).max().unwrap_or(1)
    }

    /// The answer to `STATUS "name" (...)`.
    pub(super) fn status(&self, tag: &str, asked: &str) -> Vec<u8> {
        let name = asked.split('"').nth(1).unwrap_or_default();
        let mails = self.in_folder(name);
        let unseen = mails.iter().filter(|mail| !mail.seen).count();
        let next = mails.iter().map(|mail| mail.uid).max().unwrap_or(0) + 1;
        let mut values = format!(
            "MESSAGES {} UIDNEXT {next} UIDVALIDITY {} UNSEEN {unseen}",
            mails.len(),
            self.uidvalidity
        );
        if self.condstore {
            values = format!("{values} HIGHESTMODSEQ {}", Self::highest(mails));
        }
        format!("* STATUS \"{name}\" ({values})\r\n{tag} OK done\r\n").into_bytes()
    }
}
