//! The side panel: every address with its folders, then what belongs to all of them.

use clove_ui::{
    components::{
        icon,
        phone::{SIDE_WIDTH, Tap, on_long_press, round_button, sp, wide_button},
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Rgba, SharedString, StatefulInteractiveElement as _, Styled as _, base::Button, div, px,
};

use clove_core::mail::AccountId;

use super::{Phone, frame::Room, mails::part};
use crate::nav::{Page, Sheet};

/// One entry of the panel.
struct Entry {
    id: (&'static str, usize),
    glyph: &'static str,
    tint: Option<Rgba>,
    name: SharedString,
    second: Option<SharedString>,
    count: usize,
    current: bool,
    on_tap: Tap,
}

fn sign(glyph: &'static str, tint: Option<Rgba>, cx: &Context<Phone>) -> AnyElement {
    let c = &theme::current(cx).colors;
    div()
        .size(px(40.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(13.))
        .bg(Rgba {
            a: 0.2,
            ..tint.unwrap_or(c.muted)
        })
        .child(icon(glyph, tint.unwrap_or(c.text)).size(px(21.)))
        .into_any_element()
}

fn names(name: SharedString, second: Option<SharedString>, cx: &Context<Phone>) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    let name = div()
        .truncate()
        .text_size(sp(16.))
        .font_weight(FontWeight::MEDIUM)
        .child(name);
    let second = second.map(|second| {
        div()
            .truncate()
            .text_size(sp(13.))
            .text_color(muted)
            .child(second)
    });
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(name)
        .children(second)
        .into_any_element()
}

fn entry(entry: Entry, cx: &Context<Phone>) -> AnyElement {
    let tile = sign(entry.glyph, entry.tint, cx);
    let words = names(entry.name.clone(), entry.second, cx);
    let count = (entry.count > 0).then(|| {
        div()
            .text_size(sp(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(entry.count.to_string())
    });
    let run = entry.on_tap;
    let selection = theme::current(cx).colors.selection;
    let button = Button::new(entry.id)
        .focusable(false)
        .accessibility_label(entry.name)
        .on_click(move |_, window, cx| run(window, cx))
        .w_full()
        .h(px(56.))
        .flex()
        .items_center()
        .justify_start()
        .text_left()
        .gap(px(12.))
        .pl(px(8.))
        .pr(px(12.))
        .rounded(px(18.))
        .child(tile)
        .child(words)
        .children(count);
    let current = entry.current;
    div()
        .flex_1()
        .min_w_0()
        .rounded(px(18.))
        .map_current(current, selection)
        .child(button)
        .into_any_element()
}

/// Paints the entry the user is on.
trait MapCurrent {
    fn map_current(self, current: bool, selection: Rgba) -> Self;
}

impl MapCurrent for gpui_kit::Div {
    fn map_current(self, current: bool, selection: Rgba) -> Self {
        if current { self.bg(selection) } else { self }
    }
}

impl Phone {
    fn address(&self, id: AccountId, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(account) = self.account(id) else {
            return Vec::new();
        };
        let (name, mail) = (
            SharedString::from(account.settings.name.clone()),
            SharedString::from(account.settings.address.as_str().to_owned()),
        );
        let (tint, glyph) = self
            .mark(id, cx)
            .unwrap_or_else(|| (theme::current(cx).colors.muted, "folder"));
        let number = id.0;
        let open = self.nav.unfolded == Some(number);
        let menu = Self::go(cx, move |nav| nav.sheet = Some(Sheet::Address(number)));
        let named = entry(
            Entry {
                id: ("side-address", part(number)),
                glyph,
                tint: Some(tint),
                name: name.clone(),
                second: Some(mail),
                count: self.unread(Some(id)),
                current: *self.nav.page() == Page::Inbox(Some(number)),
                on_tap: Self::go(cx, move |nav| nav.switch_to(Page::Inbox(Some(number)))),
            },
            cx,
        );
        let fold = Self::tap(cx, move |this, _, cx| {
            this.nav.unfolded = (this.nav.unfolded != Some(number)).then_some(number);
            this.changed(cx);
        });
        let glyph = if open { "down" } else { "chevron" };
        let arrow = round_button(("fold", part(number)), glyph, name, 44., false, fold, cx);
        let line = div()
            .relative()
            .flex()
            .items_center()
            .child(
                div()
                    .relative()
                    .flex_1()
                    .flex()
                    .child(named)
                    .child(on_long_press(menu)),
            )
            .child(arrow)
            .into_any_element();
        let mut lines = vec![line];
        if open {
            lines.extend(self.folders(id, tint, cx));
        }
        lines
    }

    fn shared(cx: &mut Context<Self>) -> Vec<AnyElement> {
        let waiting = [
            ("later", strings::PHONE_LATER),
            ("compose", strings::DRAFTS),
            ("send", strings::OUTBOX),
        ];
        let mut lines = vec![div().h(px(16.)).into_any_element()];
        for (at, (glyph, label)) in waiting.into_iter().enumerate() {
            let run = Self::not_yet(cx);
            lines.push(Self::line(
                ("shared", at),
                glyph,
                None,
                label.into(),
                0,
                run,
                cx,
            ));
        }
        lines
    }

    /// The settings and the looks, below the list.
    fn foot(cx: &mut Context<Self>) -> AnyElement {
        let settings = wide_button(
            "settings",
            Some("settings"),
            strings::SETTINGS,
            false,
            Self::not_yet(cx),
            cx,
        );
        let looks = round_button(
            "side-looks",
            "look",
            strings::PHONE_LOOKS,
            48.,
            true,
            Self::go(cx, |nav| nav.sheet = Some(Sheet::Looks)),
            cx,
        );
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .pt(px(8.))
            .child(div().flex_1().flex().flex_col().child(settings))
            .child(looks)
            .into_any_element()
    }

    pub(super) fn side_panel(&self, room: Room, cx: &mut Context<Self>) -> AnyElement {
        let everyone = entry(
            Entry {
                id: ("side-all", 0),
                glyph: "inbox",
                tint: None,
                name: strings::ALL_ADDRESSES.into(),
                second: None,
                count: self.unread(None),
                current: *self.nav.page() == Page::Inbox(None),
                on_tap: Self::go(cx, |nav| nav.switch_to(Page::Inbox(None))),
            },
            cx,
        );
        let mut lines = vec![div().flex().child(everyone).into_any_element()];
        let ids: Vec<AccountId> = self.book.accounts().iter().map(|a| a.id).collect();
        for id in ids {
            lines.extend(self.address(id, cx));
        }
        if self.nav.unfolded.is_none() {
            let add = strings::ADD_ADDRESS_HINT.get().into();
            let run = Self::add_address(cx);
            lines.push(Self::line(("add", 0), "plus", None, add, 0, run, cx));
        }
        lines.extend(Self::shared(cx));
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(px(SIDE_WIDTH))
            .px(px(12.))
            .pt(room.top + px(8.))
            .pb(room.low + px(8.))
            .flex()
            .flex_col()
            .child(
                div()
                    .id("side-panel")
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .overflow_y_scroll()
                    .children(lines),
            )
            .child(Self::foot(cx))
            .into_any_element()
    }
}
