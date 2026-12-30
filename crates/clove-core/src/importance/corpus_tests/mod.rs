//! Sixty made up mails as they come in, and what is expected of each.

use super::test_mail::Mail;
use crate::kinds::{Kind, kind_of};

mod automated;
mod personal;

/// What should become of a mail that can wait, or `None` if it should be important.
type Expected = Option<Kind>;

const IMPORTANT: Expected = None;

fn check(mails: Vec<(Mail, Expected)>) {
    for (one, expected) in mails {
        let verdict = one.verdict();
        let subject = &one.envelope.subject;
        assert_eq!(
            verdict.important,
            expected.is_none(),
            "{subject}: {verdict:?}"
        );
        if let Some(kind) = expected {
            assert_eq!(kind_of(&one.envelope, one.bulk), kind, "{subject}");
        }
    }
}
