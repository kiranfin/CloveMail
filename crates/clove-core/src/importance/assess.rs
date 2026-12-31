//! The verdict on one mail. Nothing here reads or writes anything.

use jiff::civil::Date;

use super::{IMPORTANT, LoginCode, Reason, code, text};
use crate::{
    dates,
    mail::{Checks, Envelope, Mailbox},
};

/// What the user said about a sender or, through a rule, about a mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// Always important.
    Always,
    /// Never important.
    Never,
}

impl Choice {
    /// What holds where the sender and a rule both say something: "never" wins.
    #[must_use]
    pub fn combined(sender: Option<Self>, rule: Option<Self>) -> Option<Self> {
        let said = [sender, rule];
        if said.contains(&Some(Self::Never)) {
            Some(Self::Never)
        } else {
            sender.or(rule)
        }
    }
}

/// What is known about a mail when it is judged.
#[derive(Clone, Copy)]
#[expect(clippy::struct_excessive_bools, reason = "each is a fact of its own")]
pub struct Facts<'a> {
    /// What the mail says about itself.
    pub envelope: &'a Envelope,
    /// What a reader would see of its content, or as much of it as there is.
    pub text: &'a str,
    /// The day it arrived, where the user is.
    pub day: Date,
    /// The addresses of the user.
    pub mine: &'a [String],
    /// Whether it has a star.
    pub starred: bool,
    /// Whether it answers a mail of the user.
    pub reply_to_mine: bool,
    /// Whether the user has written to the sender.
    pub known_sender: bool,
    /// Whether it offers to unsubscribe, as newsletters do without a mailing list.
    pub bulk: bool,
    /// Whether the sender marked it as urgent.
    pub urgent: bool,
    /// Whether it looks like spam.
    pub spam: bool,
    /// What the user said about it.
    pub choice: Option<Choice>,
}

/// Whether a mail matters, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    /// Whether it belongs on the start page.
    pub important: bool,
    /// The sum of its signs.
    pub points: i32,
    /// The signs it shows. A sign that decides stands alone.
    pub reasons: Vec<Reason>,
    /// The code to sign in that it brings. Such a mail gets its own line instead.
    pub code: Option<LoginCode>,
}

impl Verdict {
    fn decided(important: bool, reason: Reason) -> Self {
        Self {
            important,
            points: 0,
            reasons: vec![reason],
            code: None,
        }
    }

    /// The reason that is named beside the mail.
    #[must_use]
    pub fn leading(&self) -> Option<Reason> {
        Reason::leading(&self.reasons)
    }
}

/// What decides on its own, the strongest first.
fn decided(facts: &Facts<'_>) -> Option<Verdict> {
    // A forged sender must not gain from what was said about the real one.
    let trusted = facts.envelope.checks == Checks::Fine;
    if facts.starred {
        return Some(Verdict::decided(true, Reason::Starred));
    }
    match facts.choice {
        Some(Choice::Never) => Some(Verdict::decided(false, Reason::NeverImportant)),
        Some(Choice::Always) if trusted => Some(Verdict::decided(true, Reason::AlwaysImportant)),
        _ if facts.spam => Some(Verdict::decided(false, Reason::Spam)),
        _ => None,
    }
}

/// How the user was addressed.
fn addressed(facts: &Facts<'_>) -> Option<Reason> {
    let mine = |one: &Mailbox| {
        let mut mine = facts.mine.iter();
        mine.any(|my| my.eq_ignore_ascii_case(one.address()))
    };
    let (to, cc) = (&facts.envelope.to, &facts.envelope.cc);
    if to.len() + cc.len() == 1 && to.first().is_some_and(mine) {
        Some(Reason::OnlyMe)
    } else if !to.iter().any(mine) && cc.iter().any(mine) {
        Some(Reason::CopyOnly)
    } else {
        None
    }
}

/// The day a mail names to keep, read from its subject and first lines, as `day` is when it
/// arrived. `text` is what a reader would see of it.
#[must_use]
pub fn named_day(subject: &str, text: &str, day: Date) -> Option<Date> {
    let new = text::new_text(text);
    let opening = format!("{subject}\n{}", text::first_lines(&new));
    dates::deadline(&opening, day)
}

/// The signs of the text: a day to keep and a question.
fn written(facts: &Facts<'_>) -> [Option<Reason>; 2] {
    let new = text::new_text(facts.text);
    let subject = &facts.envelope.subject;
    let deadline = named_day(subject, facts.text, facts.day).map(Reason::Deadline);
    let asks = text::asks_the_reader(subject) || text::asks_the_reader(&new);
    [deadline, asks.then_some(Reason::Question)]
}

fn signs(facts: &Facts<'_>) -> Vec<Reason> {
    let envelope = facts.envelope;
    let known = facts.known_sender && envelope.checks == Checks::Fine;
    let list = envelope.list.is_some() || facts.bulk;
    let [deadline, question] = written(facts);
    let signs = [
        facts.reply_to_mine.then_some(Reason::ReplyToMine),
        known.then_some(Reason::KnownSender),
        addressed(facts),
        deadline,
        question,
        facts.urgent.then_some(Reason::Urgent),
        list.then_some(Reason::List),
        text::is_no_reply(envelope.from.address()).then_some(Reason::NoReply),
    ];
    signs.into_iter().flatten().collect()
}

/// The verdict by the points of the signs.
fn weighed(facts: &Facts<'_>) -> Verdict {
    let reasons = signs(facts);
    let points = reasons.iter().map(|reason| reason.points()).sum();
    Verdict {
        important: points >= IMPORTANT,
        points,
        reasons,
        code: None,
    }
}

/// Whether the mail of `facts` is important.
#[must_use]
pub fn assess(facts: &Facts<'_>) -> Verdict {
    let code = if facts.spam {
        None
    } else {
        code::find(&facts.envelope.subject, facts.text)
    };
    let verdict = decided(facts).unwrap_or_else(|| {
        let weighed = weighed(facts);
        // A code has its own line, so its points do not put it on the list.
        Verdict {
            important: weighed.important && code.is_none(),
            ..weighed
        }
    });
    Verdict { code, ..verdict }
}
