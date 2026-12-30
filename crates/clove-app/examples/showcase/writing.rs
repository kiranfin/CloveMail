//! What is only needed to write mails: the sender, the text and its buttons, and a draft
//! of the list.

use clove_app::{
    components::{
        AreaState, DraftRow, IconButton, SenderChip, TextArea, address_mark, area_state, format_bar,
    },
    strings,
};
use clove_core::mail::{AddressColor, AddressSymbol};
use gpui_kit::{
    AnyElement, Context, Entity, IntoElement as _, ParentElement as _, Styled as _, Window, div, px,
};

use crate::{Showcase, row, t};

pub struct State {
    text: Entity<AreaState>,
}

impl State {
    pub fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        Self {
            text: area_state(strings::TEXT_HINT, window, cx),
        }
    }
}

impl Showcase {
    pub fn writing(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let chips = [
            (
                "private",
                "kim@example.de",
                AddressSymbol::Home,
                AddressColor::Blau,
            ),
            (
                "study",
                "kim@uni.example",
                AddressSymbol::Study,
                AddressColor::Moos,
            ),
        ]
        .map(|(id, address, symbol, color)| {
            let mark = address_mark(symbol, color, cx);
            SenderChip::new(id, mark, address, |_, _, _| {})
                .chosen(id == "private")
                .into_any_element()
        });
        let text = div().h(px(70.)).child(TextArea::new(
            "sample-text",
            strings::TEXT_HINT,
            &self.writing.text,
        ));
        let draft = DraftRow::new(
            "sample-draft",
            address_mark(AddressSymbol::Home, AddressColor::Blau, cx),
            "Max Beispiel",
            t("Termine nächste Woche", "Dates next week"),
            "08:04",
            IconButton::new("sample-discard", "trash", strings::DISCARD, |_, _, _| {}),
            |_, _, _| {},
        );
        vec![
            row(chips.into()),
            text.into_any_element(),
            format_bar(false, |_, _, _| {}, |_, _| {}).into_any_element(),
            draft.into_any_element(),
        ]
    }
}
