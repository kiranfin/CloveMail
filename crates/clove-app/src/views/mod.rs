//! The screens of the app.

mod account;
mod composer;
mod day_dialog;
mod design;
mod drafts;
mod folder_dialog;
mod folders;
mod inbox;
mod keys_overview;
mod later;
mod move_picker;
mod outbox;
mod reader;
mod rules;
mod search;
mod second_start;
mod settings;
mod shell;
mod side_panel;
mod start_page;
use clove_flow::status as sync_status;
mod updates;

pub(crate) use second_start::SecondStart;
pub use shell::{
    AddAddress, Bold, CloseTab, FetchNow, FindInMail, ForgetSuggestion, Forward, GoTo, MailBigger,
    MailNormal, MailSmaller, MoveMails, NewMail, NextArea, PreviousArea, RebuildDatabase, Reply,
    ReplyAll, SearchMails, SendMail, Shell, ShowKeys, ShowRules, ShowSettings, TabLeft, TabRight,
    ToggleSidebar, Undo,
};
