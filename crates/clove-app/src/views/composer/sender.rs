//! The line "From": the chosen address, and the menu with all addresses that can write.

use clove_core::mail::{AccountId, AddressColor, AddressSymbol};
use gpui_kit::{AnyElement, Context, IntoElement as _, Window};

use super::Composer;
use crate::{
    components::{MenuItem, MenuLine, OpenMenu, SenderSelect, address_mark, form_block},
    strings,
};

/// The menu of the addresses.
#[derive(Default)]
pub(super) struct Choosing {
    pub(super) menu: Option<OpenMenu>,
    /// The menu was open when the pointer went down on the field; its click closes.
    pressed: bool,
}

impl Composer {
    /// The sign and color of the account that writes now.
    fn mark(&self) -> (AddressSymbol, AddressColor) {
        let own = self.senders.iter().find(|(a, _)| a.id == self.account);
        own.map_or((AddressSymbol::Home, AddressColor::Blau), |(a, _)| {
            (a.settings.symbol, a.settings.color)
        })
    }

    pub(super) fn sender(&self, cx: &mut Context<Self>) -> AnyElement {
        let composer = cx.entity().downgrade();
        let pressing = composer.clone();
        let (symbol, color) = self.mark();
        let select = SenderSelect::new(
            "compose-from",
            address_mark(symbol, color, cx),
            self.from.clone(),
            self.choosing.menu.as_ref().map(OpenMenu::element),
            move |_, cx| {
                // The window is closing if the composer is gone.
                let _ = pressing.update(cx, |this, _| {
                    this.choosing.pressed = this.choosing.menu.is_some();
                });
            },
            move |window, cx| {
                let _ = composer.update(cx, |this, cx| this.click_sender(window, cx));
            },
        );
        form_block(strings::FROM.get(), select.into_any_element())
    }

    fn click_sender(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.choosing.pressed) {
            self.choosing.menu = None;
        } else {
            let closed = |this: &mut Self, cx: &mut Context<Self>| {
                this.choosing.menu = None;
                cx.notify();
            };
            let lines = self.sender_lines(cx);
            self.choosing.menu = Some(OpenMenu::new(lines, None, closed, window, cx));
        }
        cx.notify();
    }

    /// Every address of every account, the chosen one ticked.
    fn sender_lines(&self, cx: &Context<Self>) -> Vec<MenuLine> {
        let composer = cx.entity().downgrade();
        let accounts = self.senders.iter();
        let all = accounts.flat_map(|(account, send)| {
            let own = [&account.settings.address].into_iter().chain(&send.aliases);
            own.map(move |address| (account, address.as_str().to_owned()))
        });
        all.map(|(account, address)| {
            let id: AccountId = account.id;
            let chosen = id == self.account && address == self.from;
            let (composer, from) = (composer.clone(), address.clone());
            let item = MenuItem::new(address, move |window, cx| {
                let pick = |this: &mut Self, cx: &mut Context<Self>| {
                    this.pick_sender(id, from.clone(), window, cx);
                };
                let _ = composer.update(cx, pick);
            });
            let item = item.mark(account.settings.symbol, account.settings.color);
            MenuLine::Item(item.checked(chosen))
        })
        .collect()
    }
}
