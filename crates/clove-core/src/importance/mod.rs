//! Which mails matter, and why. Only fixed rules: a mail gets points for what it shows, and
//! the reasons are kept so that the start page can explain itself. Nothing here learns.

mod assess;
mod code;
mod reason;
mod text;

pub use assess::{Choice, Facts, Verdict, assess, named_day};
pub use code::LoginCode;
pub use reason::{IMPORTANT, Reason};
pub(crate) use text::{asks_the_reader, ends_here, is_no_reply, words};

/// The version of these rules and of those of `glance`, whose strongest sentence is stored
/// with the verdict. A verdict stored with another one is calculated again.
pub const VERSION: u32 = 3;

#[cfg(test)]
mod corpus_tests;
#[cfg(test)]
mod test_mail;
#[cfg(test)]
mod tests;
