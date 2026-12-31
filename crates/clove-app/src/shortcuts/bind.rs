//! What of the table the window binds. The rest is heard by the view it belongs to.

use gpui_kit::KeyBinding;

use super::{Does, Place, table::TABLE};
use crate::views::{
    Bold, CloseTab, FetchNow, FindInMail, ForgetSuggestion, Forward, GoTo, MailBigger, MailNormal,
    MailSmaller, MoveMails, NewMail, NextArea, PreviousArea, Reply, ReplyAll, SearchMails,
    SendMail, ShowKeys, ShowRules, ShowSettings, TabLeft, TabRight, ToggleSidebar, Undo,
};

/// Where a key is bound. The fields would make something else of some of them, so those are
/// bound ahead of the fields too.
fn contexts(does: Does) -> &'static [Option<&'static str>] {
    match does {
        Does::Search | Does::Find => &[None, Some("Input")],
        // Ahead of the line break the fields of a mail would make of it.
        Does::Send => &[None, Some("Composer > Input")],
        Does::Bold => &[Some("Composer"), Some("Composer > Input")],
        // Ahead of "cut" in the field, which gets the keys while nothing is offered.
        Does::ForgetSuggestion => &[Some("Recipients > Input")],
        _ => &[None],
    }
}

fn bound(keys: &'static str, does: Does, context: Option<&'static str>) -> Option<KeyBinding> {
    macro_rules! bind {
        ($action:expr) => {
            KeyBinding::new(keys, $action, context)
        };
    }
    Some(match does {
        Does::NewMail => bind!(NewMail),
        Does::Reply => bind!(Reply),
        Does::ReplyAll => bind!(ReplyAll),
        Does::Forward => bind!(Forward),
        Does::Send => bind!(SendMail),
        Does::Move => bind!(MoveMails),
        Does::Undo => bind!(Undo),
        Does::Search => bind!(SearchMails),
        Does::Find => bind!(FindInMail),
        Does::FetchNow => bind!(FetchNow),
        Does::NextArea => bind!(NextArea),
        Does::PreviousArea => bind!(PreviousArea),
        Does::GoStart | Does::GoAddress => {
            let number = keys.rsplit('-').next()?.parse().ok()?;
            bind!(GoTo { number })
        }
        Does::ToggleSidebar => bind!(ToggleSidebar),
        Does::MailBigger => bind!(MailBigger),
        Does::MailSmaller => bind!(MailSmaller),
        Does::MailNormal => bind!(MailNormal),
        Does::CloseTab => bind!(CloseTab),
        Does::TabLeft => bind!(TabLeft),
        Does::TabRight => bind!(TabRight),
        Does::Settings => bind!(ShowSettings),
        Does::Rules => bind!(ShowRules),
        Does::Overview => bind!(ShowKeys),
        Does::Bold => bind!(Bold),
        Does::ForgetSuggestion => bind!(ForgetSuggestion),
        _ => return None,
    })
}

/// The bindings of the window.
pub(crate) fn bindings() -> Vec<KeyBinding> {
    let mut all = Vec::new();
    let window = TABLE
        .iter()
        .filter(|one| matches!(one.place, Place::Anywhere | Place::Composer));
    for one in window {
        for keys in one.keys {
            let contexts = contexts(one.does).iter();
            all.extend(contexts.filter_map(|&context| bound(keys, one.does, context)));
        }
    }
    all
}
