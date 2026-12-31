//! What is only needed to write mails: the sender, the text and its buttons, and a draft
//! of the list.

use clove_app::{
    components::{
        AreaState, DraftRow, FieldState, RecipientChip, RecipientField, SenderChip, Suggestion,
        TextArea, address_mark, area_state, field_state, format_bar,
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
    recipients: Entity<FieldState>,
}

impl State {
    pub fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        Self {
            text: area_state(strings::TEXT_HINT, window, cx),
            recipients: field_state("", false, window, cx),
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
            "08:04",
            |_, _, _| {},
        )
        .below([
            t("Termine nächste Woche", "Dates next week").into(),
            t(
                "Hallo Max, passt dir Dienstag?",
                "Hi Max, does Tuesday suit you?",
            )
            .into(),
        ])
        .selected(true, true);
        vec![
            row(chips.into()),
            self.sample_recipients().into_any_element(),
            text.into_any_element(),
            format_bar(false, |_, _, _| {}, |_, _| {}).into_any_element(),
            draft.into_any_element(),
        ]
    }

    fn sample_recipients(&self) -> RecipientField {
        let chip = |label: &'static str, address: &'static str, wrong| RecipientChip {
            label: label.into(),
            address: address.into(),
            wrong,
        };
        RecipientField::new("sample-to", strings::TO, &self.writing.recipients)
            .chips(
                vec![
                    chip("Max Beispiel", "max@example.de", false),
                    chip("kim@ex", "kim@ex", true),
                ],
                |_, _, _| {},
            )
            .suggestions(
                vec![Suggestion {
                    name: "Mia Muster".into(),
                    address: "mia@example.de".into(),
                }],
                0,
                |_, _, _| {},
                |_, _, _| {},
            )
    }
}
