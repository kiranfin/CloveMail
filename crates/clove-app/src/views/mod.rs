//! The screens of the app.

mod account;
mod composer;
mod day_dialog;
mod design;
mod drafts;
mod folder_dialog;
mod folders;
mod inbox;
mod later;
mod move_picker;
mod outbox;
mod reader;
mod rules;
mod search;
mod settings;
mod shell;
mod side_panel;
mod start_page;
mod sync_status;

pub use shell::{
    AddAddress, CloseTab, FindInMail, ForgetSuggestion, Forward, MoveMails, NewMail, Reply,
    ReplyAll, SearchMails, SendMail, Shell, ShowRules, ShowSettings, ToggleSidebar,
};
