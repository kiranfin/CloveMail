//! What keys, menus and buttons ask the window for.

use gpui_kit::actions;

actions!(
    clove,
    [
        /// Folds the side panel to its icons, or unfolds it.
        ToggleSidebar,
        /// Opens the dialog for a new address.
        AddAddress,
        /// Writes a new mail.
        NewMail,
        /// Replies to the sender of the picked mail.
        Reply,
        /// Replies to everyone of the picked mail.
        ReplyAll,
        /// Forwards the picked mail.
        Forward,
        /// Draws the text of mails one step larger.
        MailBigger,
        /// Draws it one step smaller.
        MailSmaller,
        /// Draws it in its usual size.
        MailNormal,
        /// Closes the draft on screen.
        CloseTab,
        /// Never offers the marked recipient suggestion again.
        ForgetSuggestion,
        /// Sends the mail on screen.
        SendMail,
        /// Searches a folder for the picked mails.
        MoveMails,
        /// Searches every address and folder.
        SearchMails,
        /// Looks through the open mail.
        FindInMail,
        /// Shows the rules of an address.
        ShowRules,
        /// Shows the page of settings.
        ShowSettings,
        /// Has the damaged database made anew, and closes the app for it.
        RebuildDatabase,
        /// Looks for new mails now.
        FetchNow,
        /// Takes back what was done last.
        Undo,
        /// Puts the keyboard into the next area of the window.
        NextArea,
        /// Puts the keyboard into the area before.
        PreviousArea,
        /// Moves the draft on screen one tab to the left.
        TabLeft,
        /// Moves the draft on screen one tab to the right.
        TabRight,
        /// Shows all keys, or closes that page.
        ShowKeys,
        /// Makes the marked words of a mail bold.
        Bold
    ]
);

/// Goes to the start page or to the inbox of an address, by its number on the keyboard.
#[derive(Debug, Clone, PartialEq, gpui_kit::Action)]
#[action(namespace = clove, no_json)]
pub struct GoTo {
    /// 1 for the start page, from 2 on the addresses.
    pub number: u8,
}
