//! What rises from the lower edge.

use clove_core::{ColorScheme, mail::AccountId, mail::Provider};
use clove_ui::{
    components::phone::{sheet, sheet_line, sp},
    strings,
};
use gpui_kit::{AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, div, px};

use super::{Phone, frame::Room};
use crate::nav::{Page, Sheet};

const SCHEMES: [&str; 9] = [
    "scheme-0", "scheme-1", "scheme-2", "scheme-3", "scheme-4", "scheme-5", "scheme-6", "scheme-7",
    "scheme-8",
];

impl Phone {
    fn more_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if matches!(self.nav.page(), Page::Reader(_)) {
            return self.reader_lines(cx);
        }
        let pick = Self::tap(cx, |this, _, cx| {
            this.nav.sheet = None;
            let first = this.listed().first().map(|mail| mail.key.0);
            if let Some(first) = first {
                this.nav.pick(first);
            }
            this.changed(cx);
        });
        let looks = Self::go(cx, |nav| nav.sheet = Some(Sheet::Looks));
        vec![
            sheet_line("sheet-pick", "check", strings::PHONE_PICK, false, pick, cx),
            sheet_line(
                "sheet-looks",
                "look",
                strings::PHONE_LOOKS,
                false,
                looks,
                cx,
            ),
        ]
    }

    fn address_lines(id: i64, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let password = Self::tap(cx, move |this, window, cx| {
            this.change_password(AccountId(id), window, cx);
        });
        let remove = Self::go(cx, move |nav| nav.sheet = Some(Sheet::Remove(id)));
        vec![
            sheet_line(
                "sheet-password",
                "lock",
                strings::PHONE_CHANGE_PASSWORD,
                false,
                password,
                cx,
            ),
            sheet_line(
                "sheet-remove",
                "trash",
                strings::REMOVE_ADDRESS,
                false,
                remove,
                cx,
            ),
        ]
    }

    fn remove_lines(id: i64, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let words = div()
            .px(px(14.))
            .pb(px(8.))
            .text_size(sp(15.))
            .child(strings::PHONE_REMOVE_DETAIL.get())
            .into_any_element();
        let remove = Self::tap(cx, move |this, window, cx| {
            this.remove_address(AccountId(id), window, cx);
        });
        let cancel = Self::go(cx, |nav| nav.sheet = None);
        vec![
            words,
            sheet_line("sheet-confirm", "trash", strings::REMOVE, false, remove, cx),
            sheet_line("sheet-cancel", "close", strings::CANCEL, false, cancel, cx),
        ]
    }

    fn remove_address(
        &mut self,
        id: AccountId,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) {
        self.nav.sheet = None;
        // What the spam filter learned stays, as on the PC unless asked.
        if self.book.remove(id, false).is_err() {
            self.say(strings::DATABASE_FAILED.get(), cx);
        } else {
            let before = self.nav.page().clone();
            self.nav.unfolded = None;
            self.nav.switch_to(Page::Start);
            self.arrive(&before, window, cx);
            self.restart(cx);
        }
        self.changed(cx);
    }

    fn provider_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let providers = [
            Provider::Gmail,
            Provider::Microsoft,
            Provider::Gmx,
            Provider::WebDe,
            Provider::ICloud,
            Provider::Yahoo,
            Provider::TOnline,
            Provider::Other,
        ];
        providers
            .into_iter()
            .enumerate()
            .map(|(at, provider)| {
                let choose = Self::tap(cx, move |this, window, cx| {
                    this.choose_provider(provider, window, cx);
                });
                let chosen = self.setup.chosen() == Some(provider);
                let name = strings::provider_name(provider);
                sheet_line(("provider", at), "mail", name, chosen, choose, cx)
            })
            .collect()
    }

    fn look_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        ColorScheme::ALL
            .into_iter()
            .zip(SCHEMES)
            .map(|(scheme, id)| {
                let choose = Self::tap(cx, move |this, _, cx| this.use_scheme(scheme, cx));
                let chosen = self.scheme == scheme;
                let name = strings::scheme(scheme);
                sheet_line(id, "look", name, chosen, choose, cx)
            })
            .collect()
    }

    pub(super) fn open_sheet(&self, room: Room, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (title, lines) = match self.nav.sheet.clone()? {
            Sheet::More => (strings::PHONE_MORE.get().to_owned(), self.more_lines(cx)),
            Sheet::Asked => self.asked_sheet(cx)?,
            Sheet::Links => (strings::LINKS.get().to_owned(), self.link_lines(cx)),
            Sheet::Looks => (strings::PHONE_LOOKS.get().to_owned(), self.look_lines(cx)),
            Sheet::Providers => (strings::PROVIDER.get().to_owned(), self.provider_lines(cx)),
            Sheet::Address(id) => {
                let name = self.account(AccountId(id))?.settings.name.clone();
                (name, Self::address_lines(id, cx))
            }
            Sheet::Remove(id) => (
                strings::REMOVE_TITLE.get().to_owned(),
                Self::remove_lines(id, cx),
            ),
            Sheet::About(name) => {
                let line = sheet_line(
                    "sheet-later",
                    "folder",
                    strings::PHONE_NOT_YET,
                    false,
                    Self::go(cx, |nav| nav.sheet = None),
                    cx,
                );
                (name, vec![line])
            }
        };
        let close = Self::go(cx, |nav| nav.sheet = None);
        Some(sheet(title, lines, f32::from(room.low), close, cx))
    }
}
