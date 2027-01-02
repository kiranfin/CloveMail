//! The last page of adding an address: what it is called and how it is marked.

use clove_core::mail::{AddressColor, AddressSymbol};
use clove_ui::{
    components::{address_color, icon, phone::asked_field, symbol_glyph},
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Rgba, SharedString, Styled as _,
    base::Button, div, prelude::FluentBuilder as _, px,
};

use super::{
    Phone,
    parts::{label, quiet},
};

impl Phone {
    /// A round thing to pick, with a ring around the chosen one.
    fn pickable(
        id: (&'static str, usize),
        name: SharedString,
        chosen: bool,
        back: Rgba,
        content: Option<AnyElement>,
        choose: clove_ui::components::phone::Tap,
        cx: &Context<Self>,
    ) -> AnyElement {
        let accent = theme::current(cx).colors.accent;
        Button::new(id)
            .focusable(false)
            .accessibility_label(name)
            .on_click(move |_, window, cx| choose(window, cx))
            .size(px(44.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(14.))
            .bg(back)
            .when(chosen, |this| this.border_2().border_color(accent))
            .children(content)
            .into_any_element()
    }

    /// The signs to pick from, in the color of the address.
    fn signs(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let tint = address_color(self.setup.color, cx);
        AddressSymbol::ALL
            .into_iter()
            .enumerate()
            .map(|(at, symbol)| {
                let choose = Self::tap(cx, move |this, _, cx| {
                    this.setup.symbol = symbol;
                    cx.notify();
                });
                let glyph = icon(symbol_glyph(symbol), tint).size(px(22.));
                Self::pickable(
                    ("sign", at),
                    strings::symbol(symbol).get().into(),
                    self.setup.symbol == symbol,
                    Rgba { a: 0.2, ..tint },
                    Some(glyph.into_any_element()),
                    choose,
                    cx,
                )
            })
            .collect()
    }

    fn colors(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        AddressColor::ALL
            .into_iter()
            .enumerate()
            .map(|(at, color)| {
                let choose = Self::tap(cx, move |this, _, cx| {
                    this.setup.color = color;
                    cx.notify();
                });
                Self::pickable(
                    ("color", at),
                    strings::color_name(color).get().into(),
                    self.setup.color == color,
                    address_color(color, cx),
                    None,
                    choose,
                    cx,
                )
            })
            .collect()
    }

    pub(super) fn name_page(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let address = self.setup.added.as_ref();
        let address = address.map_or("", |a| a.settings.address.as_str());
        let signed = format!("{address} {}", strings::PHONE_SIGNED_IN.get());
        let row = |items: Vec<AnyElement>| {
            let row = div().px(px(14.)).flex().flex_wrap().gap(px(6.));
            row.children(items).into_any_element()
        };
        let name = asked_field(
            "ask-name",
            strings::NAME.get(),
            &self.setup.fields.name,
            None,
            None,
            cx,
        );
        vec![
            quiet(signed, cx),
            name,
            quiet(strings::PHONE_NAME_NOTE.get(), cx),
            label(strings::SYMBOL.get(), cx),
            row(self.signs(cx)),
            label(strings::COLOR.get(), cx),
            row(self.colors(cx)),
        ]
    }
}
