//! Where the open mail leads, as a list for those who cannot click into its text.

use clove_core::mail::LinkTarget;
use gpui_kit::{AnyElement, Context, IntoElement as _, ParentElement as _, Window, div};

use super::{Opened, Reader, SpamState};
use crate::{
    components::{MenuItem, MenuLine, OpenMenu, TextButton},
    strings,
};

/// Links that are listed at most.
const LISTED: usize = 100;
/// Letters of an address that are shown. Its host stands at the front.
const SHOWN: usize = 80;

/// What an entry says: where the link really leads, never the words the mail put on it.
fn entry(link: &str) -> String {
    let target = LinkTarget::of(link);
    let mut address: String = target.address.chars().take(SHOWN).collect();
    if address.len() < target.address.len() {
        address.push('…');
    }
    match target.real_host {
        Some(host) => format!("{} {host}: {address}", strings::LINK_REALLY_LEADS),
        None => address,
    }
}

impl Reader {
    /// The button that lists the links, if the mail has any that may be followed.
    pub(super) fn links_button(
        &self,
        opened: &Opened,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let count = opened.document.targets().len();
        if count == 0 || self.spam == SpamState::Folder {
            return None;
        }
        let open = cx.listener(|this: &mut Self, _, window, cx| this.open_links(window, cx));
        let label = format!("{} ({count})", strings::LINKS);
        let button = TextButton::new("mail-links", label, strings::LINKS_HINT.get(), open)
            .menu_open(self.links.is_some());
        let menu = self.links.as_ref().map(OpenMenu::element);
        Some(div().child(button).children(menu).into_any_element())
    }

    fn open_links(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let super::State::Ready(opened) = &self.state else {
            return;
        };
        let targets = opened.document.targets().into_iter().take(LISTED);
        let lines = targets.map(|link| {
            let link = link.to_owned();
            let label = entry(&link);
            MenuLine::Item(MenuItem::new(label, move |_, cx| cx.open_url(&link)))
        });
        let closed = |this: &mut Self, cx: &mut Context<Self>| {
            this.links = None;
            cx.notify();
        };
        self.links = Some(OpenMenu::new(lines.collect(), None, closed, window, cx));
        cx.notify();
    }
}
