//! The screens of the app.

mod account;
mod composer;
mod drafts;
mod inbox;
mod reader;
mod shell;
mod side_panel;
mod start_page;
mod sync_status;

pub use shell::{
    AddAddress, CloseTab, ForgetSuggestion, Forward, NewMail, Reply, ReplyAll, Shell, ToggleSidebar,
};
