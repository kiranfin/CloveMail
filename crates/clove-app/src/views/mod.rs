//! The screens of the app.

mod account;
mod composer;
mod drafts;
mod folder_dialog;
mod folders;
mod inbox;
mod move_picker;
mod outbox;
mod reader;
mod shell;
mod side_panel;
mod start_page;
mod sync_status;

pub use shell::{
    AddAddress, CloseTab, ForgetSuggestion, Forward, MoveMails, NewMail, Reply, ReplyAll, SendMail,
    Shell, ToggleSidebar,
};
