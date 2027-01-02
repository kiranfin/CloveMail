//! What rises from the lower edge.

use clove_core::ColorScheme;
use clove_ui::{
    components::phone::{sheet, sheet_line},
    strings,
};
use gpui_kit::{AnyElement, Context};

use super::{Phone, frame::Room};
use crate::nav::Sheet;

const SCHEMES: [&str; 9] = [
    "scheme-0", "scheme-1", "scheme-2", "scheme-3", "scheme-4", "scheme-5", "scheme-6", "scheme-7",
    "scheme-8",
];

impl Phone {
    fn more_lines(cx: &mut Context<Self>) -> Vec<AnyElement> {
        let pick = Self::tap(cx, |this, _, cx| {
            this.nav.sheet = None;
            let first = this.listed().first().map(|mail| mail.id);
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
            Sheet::More => (strings::PHONE_MORE.get().to_owned(), Self::more_lines(cx)),
            Sheet::Looks => (strings::PHONE_LOOKS.get().to_owned(), self.look_lines(cx)),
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
