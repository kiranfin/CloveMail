//! The table itself.

use super::{Does, Place, Shortcut};
use crate::strings as s;

const fn row(place: Place, does: Does, keys: &'static [&'static str], label: s::Text) -> Shortcut {
    Shortcut {
        place,
        does,
        keys,
        label,
    }
}

use Does as D;
use Place::{Anywhere, Composer, Drafts, List, Reader, Start, Tree};

/// Every key, in the order the overview shows them.
pub(super) const TABLE: &[Shortcut] = &[
    row(Anywhere, D::NewMail, &["ctrl-n"], s::NEW_MAIL),
    row(Anywhere, D::Reply, &["ctrl-r"], s::REPLY),
    row(Anywhere, D::ReplyAll, &["ctrl-shift-r"], s::REPLY_ALL),
    row(Anywhere, D::Forward, &["ctrl-shift-f"], s::FORWARD),
    row(Anywhere, D::Send, &["ctrl-enter"], s::SEND),
    row(Anywhere, D::Move, &["ctrl-shift-v"], s::MOVE),
    row(Anywhere, D::Undo, &["ctrl-z"], s::KEY_UNDO),
    row(Anywhere, D::Search, &["ctrl-k"], s::SEARCH),
    row(Anywhere, D::Find, &["ctrl-f"], s::FIND_IN_MAIL),
    row(Anywhere, D::FetchNow, &["f5"], s::KEY_FETCH),
    row(Anywhere, D::NextArea, &["f6"], s::KEY_NEXT_AREA),
    row(
        Anywhere,
        D::PreviousArea,
        &["shift-f6"],
        s::KEY_PREVIOUS_AREA,
    ),
    row(Anywhere, D::Tab, &["tab", "shift-tab"], s::KEY_TAB),
    row(Anywhere, D::GoStart, &["ctrl-1"], s::START),
    row(
        Anywhere,
        D::GoAddress,
        &[
            "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-5", "ctrl-6", "ctrl-7", "ctrl-8", "ctrl-9",
        ],
        s::KEY_ADDRESSES,
    ),
    row(Anywhere, D::ToggleSidebar, &["ctrl-b"], s::KEY_SIDEBAR),
    row(
        Anywhere,
        D::MailBigger,
        &["ctrl-+", "ctrl-="],
        s::KEY_MAIL_BIGGER,
    ),
    row(Anywhere, D::MailSmaller, &["ctrl--"], s::KEY_MAIL_SMALLER),
    row(Anywhere, D::MailNormal, &["ctrl-0"], s::KEY_MAIL_NORMAL),
    row(Anywhere, D::CloseTab, &["ctrl-w"], s::KEY_CLOSE_TAB),
    row(
        Anywhere,
        D::TabLeft,
        &["ctrl-shift-pageup"],
        s::KEY_TAB_LEFT,
    ),
    row(
        Anywhere,
        D::TabRight,
        &["ctrl-shift-pagedown"],
        s::KEY_TAB_RIGHT,
    ),
    row(Anywhere, D::Settings, &["ctrl-,"], s::KEY_SETTINGS),
    row(Anywhere, D::Rules, &["ctrl-shift-e"], s::RULES),
    row(Anywhere, D::Overview, &["f1"], s::KEYS_TITLE),
    row(Anywhere, D::Close, &["escape"], s::KEY_CLOSE),
    row(
        List,
        D::Step,
        &["up", "down", "pageup", "pagedown", "home", "end"],
        s::KEY_STEP,
    ),
    row(List, D::Archive, &["e"], s::ARCHIVE),
    row(List, D::Trash, &["delete"], s::KEY_TRASH),
    row(List, D::ToggleSeen, &["u"], s::KEY_SEEN),
    row(List, D::ToggleSpam, &["j"], s::KEY_SPAM),
    row(List, D::SelectAll, &["ctrl-a"], s::SELECT_ALL),
    row(List, D::Menu, &["shift-f10", "menu"], s::KEY_MENU),
    row(
        Tree,
        D::Step,
        &[
            "up", "down", "left", "right", "pageup", "pagedown", "home", "end",
        ],
        s::KEY_STEP,
    ),
    row(Tree, D::Open, &["enter", "space"], s::KEY_OPEN),
    row(Tree, D::RenameFolder, &["f2"], s::RENAME_FOLDER),
    row(Tree, D::DeleteFolder, &["delete"], s::DELETE_FOLDER),
    row(Tree, D::MoveUp, &["ctrl-shift-up"], s::MOVE_UP),
    row(Tree, D::MoveDown, &["ctrl-shift-down"], s::MOVE_DOWN),
    row(Tree, D::Menu, &["shift-f10", "menu"], s::KEY_MENU),
    row(Start, D::Step, &["up", "down", "home", "end"], s::KEY_STEP),
    row(Start, D::Open, &["enter"], s::READ_MAIL),
    row(Start, D::TickOff, &["space"], s::TICK_OFF),
    row(
        Drafts,
        D::Step,
        &["up", "down", "pageup", "pagedown", "home", "end"],
        s::KEY_STEP,
    ),
    row(Drafts, D::Open, &["enter"], s::KEY_OPEN),
    row(Drafts, D::DiscardDraft, &["delete"], s::DISCARD),
    row(
        Reader,
        D::Step,
        &["up", "down", "pageup", "pagedown", "home", "end"],
        s::KEY_SCROLL,
    ),
    row(Composer, D::Bold, &["ctrl-b"], s::BOLD),
    row(
        Composer,
        D::ForgetSuggestion,
        &["shift-delete"],
        s::FORGET_SUGGESTION,
    ),
];
