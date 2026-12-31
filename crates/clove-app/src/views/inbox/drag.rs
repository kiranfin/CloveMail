//! Mails that are dragged onto a folder.

use std::sync::Arc;

use clove_core::mail::{AccountId, MessageKey};
use clove_store::ListedMail;
use gpui_kit::SharedString;

use super::Inbox;
use crate::strings;

/// What a drag of rows carries.
#[derive(Debug, Clone)]
pub(crate) struct DraggedMails {
    /// The address all of them came to, `None` if they are of several: those go nowhere.
    pub(crate) account: Option<AccountId>,
    pub(crate) keys: Arc<[MessageKey]>,
}

/// What a drag that starts on a row that is not picked takes along, and the words that
/// follow the pointer. It looks at nothing but its own mail, as it runs for every row.
pub(super) fn dragged_alone(mail: &ListedMail) -> (DraggedMails, SharedString) {
    let dragged = DraggedMails {
        account: Some(mail.account),
        keys: Arc::new([mail.key]),
    };
    (dragged, strings::ONE_MAIL.into())
}

impl Inbox {
    /// The same for a drag of a picked row, which takes all picked ones along. It walks
    /// through the whole list, so the rows share one.
    pub(super) fn dragged_picked(&self) -> (DraggedMails, SharedString) {
        let keys = self.picked_keys();
        let label: SharedString = match keys.len() {
            1 => strings::ONE_MAIL.into(),
            count => format!("{count} {}", strings::MAILS).into(),
        };
        let account = self.account_of(&keys);
        let keys = keys.into();
        (DraggedMails { account, keys }, label)
    }
}
