//! Made up mails for the tests of importance and kinds.

use jiff::civil::{Date, date};

use super::{Choice, Facts, Verdict, assess};
use crate::mail::{Checks, Envelope, Mailbox};

/// The user of the made up mails.
pub(super) const ME: &str = "jo@example.org";
pub(super) const DAY: Date = date(2026, 12, 28);

/// A mail and what is known about it.
#[derive(Default)]
#[expect(clippy::struct_excessive_bools, reason = "each is a fact of its own")]
pub(super) struct Mail {
    pub(super) envelope: Envelope,
    pub(super) text: &'static str,
    pub(super) starred: bool,
    pub(super) reply_to_mine: bool,
    pub(super) known: bool,
    pub(super) bulk: bool,
    pub(super) urgent: bool,
    pub(super) spam: bool,
    pub(super) choice: Option<Choice>,
}

/// A mail to more than the user, which by itself shows no sign at all.
pub(super) fn mail(from: &str, subject: &str, text: &'static str) -> Mail {
    let envelope = Envelope {
        from: Mailbox::new("", from),
        to: vec![Mailbox::new("", ME), Mailbox::new("", "kim@example.org")],
        subject: subject.to_owned(),
        ..Envelope::default()
    };
    Mail {
        envelope,
        text,
        ..Mail::default()
    }
}

impl Mail {
    pub(super) fn only_me(mut self) -> Self {
        self.envelope.to = vec![Mailbox::new("", ME)];
        self
    }

    pub(super) fn copy_only(mut self) -> Self {
        self.envelope.to = vec![Mailbox::new("", "kim@example.org")];
        self.envelope.cc = vec![Mailbox::new("", ME)];
        self
    }

    pub(super) fn list(mut self) -> Self {
        self.envelope.list = Some("news.example.com".to_owned());
        self
    }

    pub(super) fn checks(mut self, checks: Checks) -> Self {
        self.envelope.checks = checks;
        self
    }

    pub(super) fn known(mut self) -> Self {
        self.known = true;
        self
    }

    pub(super) fn reply(mut self) -> Self {
        self.reply_to_mine = true;
        self
    }

    pub(super) fn starred(mut self) -> Self {
        self.starred = true;
        self
    }

    pub(super) fn bulk(mut self) -> Self {
        self.bulk = true;
        self
    }

    pub(super) fn urgent(mut self) -> Self {
        self.urgent = true;
        self
    }

    pub(super) fn spam(mut self) -> Self {
        self.spam = true;
        self
    }

    pub(super) fn chosen(mut self, choice: Choice) -> Self {
        self.choice = Some(choice);
        self
    }

    pub(super) fn verdict(&self) -> Verdict {
        let mine = [ME.to_owned()];
        assess(&Facts {
            envelope: &self.envelope,
            text: self.text,
            day: DAY,
            mine: &mine,
            starred: self.starred,
            reply_to_mine: self.reply_to_mine,
            known_sender: self.known,
            bulk: self.bulk,
            urgent: self.urgent,
            spam: self.spam,
            choice: self.choice,
        })
    }
}
