//! The spam filter: what is looked at in a mail and how much that looks like spam. It learns
//! only from what the user says, and everything stays on this PC. The clues are words of
//! mails, so nothing here writes them out when it is debug printed.

mod clues;
mod score;

pub use clues::Clues;
pub use score::{NEEDED, Tally, Verdict, never_spam, score};
