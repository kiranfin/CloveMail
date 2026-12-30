//! Mails that are dragged onto a folder.

use clove_core::mail::{AccountId, MessageKey};

use super::Inbox;
use crate::strings;

/// What a drag of rows carries.
#[derive(Debug, Clone)]
pub(crate) struct DraggedMails {
    /// The address all of them came to, `None` if they are of several: those go nowhere.
    pub(crate) account: Option<AccountId>,
    pub(crate) keys: Vec<MessageKey>,
}

impl Inbox {
    /// What a drag that starts on `key` takes along, and the words that follow the pointer.
    pub(super) fn dragged(&self, key: MessageKey) -> (DraggedMails, String) {
        let keys = if self.selection.contains(key) {
            self.picked_keys()
        } else {
            vec![key]
        };
        let label = match keys.len() {
            1 => strings::ONE_MAIL.get().to_owned(),
            count => format!("{count} {}", strings::MAILS),
        };
        let account = self.account_of(&keys);
        (DraggedMails { account, keys }, label)
    }
}
