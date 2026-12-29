//! The subject of a reply or a forwarded mail, without prefixes piling up.

use crate::mail::clean_subject;

/// What mail programs put in front of a reply, in the languages that are likely to arrive.
const REPLY: &[&str] = &["re", "aw", "antw", "sv"];
/// The same for forwarded mails.
const FORWARD: &[&str] = &["fwd", "fw", "wg"];

/// The subject without the prefixes of `kinds` in front, also numbered ones like `Re[2]:`.
fn without<'a>(mut subject: &'a str, kinds: &[&str]) -> &'a str {
    while let Some((head, rest)) = subject.split_once(':') {
        let word = head.split('[').next().unwrap_or_default().trim();
        if !kinds.iter().any(|kind| word.eq_ignore_ascii_case(kind)) {
            break;
        }
        subject = rest.trim_start();
    }
    subject
}

fn prefixed(prefix: &str, subject: &str, kinds: &[&str]) -> String {
    let subject = clean_subject(subject);
    format!("{prefix}: {}", without(&subject, kinds))
        .trim_end()
        .to_owned()
}

/// The subject of an answer: exactly one `Re:`.
#[must_use]
pub fn reply_subject(subject: &str) -> String {
    prefixed("Re", subject, REPLY)
}

/// The subject of a forwarded mail: exactly one `Fwd:`.
#[must_use]
pub fn forward_subject(subject: &str) -> String {
    prefixed("Fwd", subject, FORWARD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reply_has_one_prefix_however_long_the_exchange() {
        for subject in ["Plan", "Re: Plan", "AW: Re: aw: Plan", "Re[3]: SV: Plan"] {
            assert_eq!(reply_subject(subject), "Re: Plan", "{subject}");
        }
        assert_eq!(reply_subject("Meeting: Monday"), "Re: Meeting: Monday");
        assert_eq!(reply_subject("WG: Plan"), "Re: WG: Plan");
        assert_eq!(reply_subject(""), "Re:");
    }

    #[test]
    fn forwarding_keeps_one_prefix_too() {
        assert_eq!(forward_subject("WG: Fwd: Plan"), "Fwd: Plan");
        assert_eq!(forward_subject("Re: Plan"), "Fwd: Re: Plan");
    }

    #[test]
    fn a_subject_cannot_bring_a_header_along() {
        let subject = reply_subject("Hi\r\nBcc: thief@evil.example");

        assert!(!subject.contains(['\r', '\n']), "{subject}");
    }
}
