//! A mail while it is written.

use std::fmt;

use super::Thread;
use crate::mail::{AccountId, Mailbox};

/// Which draft, stable until it is sent or thrown away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DraftId(pub i64);

/// Everything the composer holds, so that closing, a crash or "undo" bring it back as it was.
#[derive(Clone, PartialEq, Eq)]
pub struct Draft {
    /// The account that sends it.
    pub account: AccountId,
    /// The sender address, the account's own or an alias.
    pub from: String,
    /// To.
    pub to: Vec<Mailbox>,
    /// Cc.
    pub cc: Vec<Mailbox>,
    /// Bcc. Kept in the sent copy, never in what goes to the server.
    pub bcc: Vec<Mailbox>,
    /// The subject as typed.
    pub subject: String,
    /// The text in Markdown.
    pub text: String,
    /// Where the cursor stood, in bytes of the text.
    pub cursor: usize,
    /// The conversation it answers.
    pub thread: Thread,
}

impl Draft {
    /// An empty mail from this address.
    #[must_use]
    pub fn new(account: AccountId, from: String) -> Self {
        Self {
            account,
            from,
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: String::new(),
            text: String::new(),
            cursor: 0,
            thread: Thread::default(),
        }
    }

    /// Whether there is nothing worth keeping yet. Sender and thread are filled in by the
    /// app and do not count.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.to.is_empty()
            && self.cc.is_empty()
            && self.bcc.is_empty()
            && self.subject.trim().is_empty()
            && self.text.trim().is_empty()
    }
}

impl fmt::Debug for Draft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Draft")
            .field("account", &self.account)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_counts_once_something_was_written() {
        let mut draft = Draft::new(AccountId(1), "me@example.org".to_owned());
        draft.text = " \n".to_owned();
        assert!(draft.is_empty());

        draft.subject = "secret".to_owned();
        assert!(!draft.is_empty());
        assert!(!format!("{draft:?}").contains("secret"));
    }
}
