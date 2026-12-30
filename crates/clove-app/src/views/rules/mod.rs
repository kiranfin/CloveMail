//! The rules of one address: the page, the dialog that writes a rule and the one that copies
//! them.

mod copy;
mod editor;
mod editor_draw;
mod editor_rows;
mod form;
mod lines;
mod page;
mod preview;
mod preview_draw;
mod sentence;

pub(crate) use copy::{CopyDialog, CopyDone};
pub(crate) use editor::{EditorDone, RuleEditor, Start};
pub(crate) use page::{RuleAsked, RulesPage};
