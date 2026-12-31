//! The user's word on picked mails: spam, or not.

use clove_core::mail::{FolderRole, MessageKey};
use gpui_kit::Context;

use super::Inbox;

impl Inbox {
    /// Whether a mail lies in a spam folder.
    pub(super) fn in_spam_folder(&self, key: MessageKey) -> bool {
        let Some(folder) = self.folder_of(key) else {
            return false;
        };
        let mut folders = self.folders.values().flatten();
        folders.any(|one| one.id == folder && one.role == Some(FolderRole::Spam))
    }

    /// Whether every one of these mails counts as spam now, so that "not spam" is offered.
    pub(crate) fn counts_as_spam(&self, keys: &[MessageKey]) -> bool {
        let mut mails = self.mails_of(keys);
        !keys.is_empty() && mails.all(|mail| mail.spam || self.in_spam_folder(mail.key))
    }

    /// Says the other of what the picked mails count as.
    pub(crate) fn toggle_spam(&mut self, cx: &mut Context<Self>) {
        let keys = self.picked_keys();
        self.say_spam(&keys, !self.counts_as_spam(&keys), cx);
    }
}
