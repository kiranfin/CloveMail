//! The rules for writing mails: who a reply goes to, what it quotes, what is asked before
//! sending, the HTML that is made and the states a mail goes through on its way out.

mod answer;
mod checks;
mod draft;
mod format;
mod markdown;
mod outbox;
mod quote;
mod recipients;
mod reply;
mod sender;
mod signature;
mod size;
mod subject;
mod suggest;
mod thread;

pub use answer::{Answer, Answered, answer, in_intro};
pub use checks::{Question, questions};
pub use draft::{Draft, DraftFile, DraftId};
pub use format::{Edit, Format, format};
pub use markdown::to_html;
pub use outbox::{Event, Failure, State, after, after_restart};
pub use quote::{quoted, without_quote};
pub use recipients::{all_usable, parse_recipient, split_recipients, typed_recipients};
pub use reply::{Original, Recipients, reply, reply_all};
pub use sender::{Identity, identities, new_mail_sender, reply_sender};
pub use signature::resigned;
pub use size::{SizeNote, size_note};
pub use subject::{forward_subject, reply_subject};
pub use suggest::{Contact, suggest};
pub use thread::{Thread, reply_thread};
