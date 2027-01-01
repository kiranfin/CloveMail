//! Every key of the app in one table: what the window binds, what the lists hear, what menus
//! and tooltips name and what the overview shows all come from here, so that none of them can
//! become outdated.

mod bind;
mod table;

use gpui_kit::{Keystroke, SharedString};

pub(crate) use bind::bindings;
use table::TABLE;

use crate::strings;

/// Where a key is heard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Anywhere,
    List,
    Tree,
    Start,
    Drafts,
    Reader,
    Composer,
}

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Does {
    NewMail,
    Reply,
    ReplyAll,
    Forward,
    Send,
    Move,
    Undo,
    Search,
    Find,
    FetchNow,
    NextArea,
    PreviousArea,
    /// Heard by the toolkit.
    Tab,
    GoStart,
    GoAddress,
    ToggleSidebar,
    MailBigger,
    MailSmaller,
    MailNormal,
    CloseTab,
    TabLeft,
    TabRight,
    Settings,
    Rules,
    Overview,
    /// Heard by whatever is open.
    Close,
    /// Moving through what is listed.
    Step,
    Archive,
    Trash,
    ToggleSeen,
    ToggleSpam,
    SelectAll,
    Menu,
    Open,
    RenameFolder,
    DeleteFolder,
    MoveUp,
    MoveDown,
    TickOff,
    DiscardDraft,
    Bold,
    ForgetSuggestion,
}

/// One line of the table.
pub(crate) struct Shortcut {
    pub(crate) place: Place,
    pub(crate) does: Does,
    /// As GPUI writes them.
    pub(crate) keys: &'static [&'static str],
    pub(crate) label: strings::Text,
}

/// The lines of a place.
pub(crate) fn of(place: Place) -> impl Iterator<Item = &'static Shortcut> {
    TABLE.iter().filter(move |one| one.place == place)
}

/// Whether `stroke` is the key written as `keys`, with exactly its modifiers.
fn is(keys: &'static str, stroke: &Keystroke) -> bool {
    let held = stroke.modifiers;
    Keystroke::parse(keys).is_ok_and(|wanted| {
        let want = wanted.modifiers;
        wanted.key == stroke.key
            && (want.control, want.shift, want.alt) == (held.control, held.shift, held.alt)
    })
}

/// What the key pressed at `place` does.
pub(crate) fn pressed(place: Place, stroke: &Keystroke) -> Option<Does> {
    of(place)
        .find(|one| one.keys.iter().any(|keys| is(keys, stroke)))
        .map(|one| one.does)
}

/// The name of one key, such as "Strg+Umschalt+R".
fn key_name(keys: &str) -> String {
    // The minus key would be lost between the dashes that join the parts.
    let (held, minus) = match keys.strip_suffix("--") {
        Some(held) => (held, Some("-".to_owned())),
        None => (keys, None),
    };
    let parts = held.split('-').map(|part| match part {
        "ctrl" => strings::CTRL.get().to_owned(),
        "shift" => strings::SHIFT.get().to_owned(),
        "enter" => strings::ENTER.get().to_owned(),
        "delete" => strings::DEL.get().to_owned(),
        "escape" => "Esc".to_owned(),
        "space" => strings::SPACE.get().to_owned(),
        "up" => "↑".to_owned(),
        "down" => "↓".to_owned(),
        "left" => "←".to_owned(),
        "right" => "→".to_owned(),
        "home" => strings::HOME.get().to_owned(),
        "end" => strings::END.get().to_owned(),
        "pageup" => strings::PAGE_UP.get().to_owned(),
        "pagedown" => strings::PAGE_DOWN.get().to_owned(),
        "menu" => strings::MENU_KEY.get().to_owned(),
        "tab" => "Tab".to_owned(),
        other => other.to_uppercase(),
    });
    parts.chain(minus).collect::<Vec<_>>().join("+")
}

/// All keys of a line in words. A run of numbers is said by its ends.
pub(crate) fn keys_in_words(one: &Shortcut) -> String {
    if one.does == Does::GoAddress {
        let ends = [one.keys.first(), one.keys.last()];
        let ends: Vec<_> = ends.into_iter().flatten().map(|k| key_name(k)).collect();
        return ends.join(" … ");
    }
    let names: Vec<_> = one.keys.iter().map(|keys| key_name(keys)).collect();
    names.join(", ")
}

/// The first key that does `does`, for a menu or a tooltip.
pub(crate) fn hint(does: Does) -> SharedString {
    let line = TABLE.iter().find(|one| one.does == does);
    let first = line.and_then(|one| one.keys.first());
    first.map_or_else(SharedString::default, |keys| key_name(keys).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ctrl+B is bold while a mail is written, and folds the side panel elsewhere.
    const MEANT: [(&str, Place); 1] = [("ctrl-b", Place::Composer)];

    #[test]
    fn no_key_has_two_meanings_in_the_same_place() {
        for (at, one) in TABLE.iter().enumerate() {
            for other in &TABLE[at + 1..] {
                let shared = one.keys.iter().filter(|key| other.keys.contains(key));
                for &key in shared {
                    assert_ne!(one.place, other.place, "{key} twice in {:?}", one.place);
                    let places = [one.place, other.place];
                    if places.contains(&Place::Anywhere) {
                        let meant = MEANT
                            .iter()
                            .any(|&(k, place)| k == key && places.contains(&place));
                        assert!(meant, "{key} means something else in {places:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn every_key_of_the_table_can_be_read() {
        for keys in TABLE.iter().flat_map(|one| one.keys) {
            assert!(Keystroke::parse(keys).is_ok(), "{keys}");
        }
    }

    #[test]
    fn the_minus_key_is_named() {
        assert!(key_name("ctrl--").ends_with("+-"));
    }

    #[test]
    fn a_key_is_found_only_with_exactly_its_modifiers() {
        let stroke = |keys| Keystroke::parse(keys).unwrap();
        assert_eq!(pressed(Place::List, &stroke("e")), Some(Does::Archive));
        assert_eq!(pressed(Place::List, &stroke("ctrl-e")), None);
        assert_eq!(pressed(Place::Tree, &stroke("e")), None);
    }
}
