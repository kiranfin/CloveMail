//! Links of a mail: all of them listed, and one before it is followed.

use clove_core::{mail::LinkTarget, mail::host_of};
use clove_ui::{
    components::{
        icon,
        phone::{sheet_entry, sp, wide_button},
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, ClipboardItem, Context, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, base::TestSupportExt as _, div, px,
};

use super::{Phone, opened::Asked};

/// Links that are listed at most.
const LISTED: usize = 100;

/// The name of the host if the address has one, else the address.
fn headline(link: &str, target: &LinkTarget) -> String {
    let host = target.real_host.clone().or_else(|| host_of(link));
    host.unwrap_or_else(|| target.address.clone())
}

impl Phone {
    /// All links of the mail, by where they lead.
    pub(super) fn link_lines(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(shown) = self.shown() else {
            return Vec::new();
        };
        let targets = shown.document.targets().into_iter().take(LISTED);
        let targets: Vec<String> = targets.map(str::to_owned).collect();
        targets
            .into_iter()
            .enumerate()
            .map(|(at, link)| {
                let target = LinkTarget::of(&link);
                let warn = target.real_host.is_some();
                let words = (headline(&link, &target).into(), target.address.into());
                let ask = Self::tap(cx, move |this, _, cx| {
                    this.ask(Asked::Link(link.clone()), cx);
                });
                let glyph = if warn { "warn" } else { "external" };
                sheet_entry(("link", at), glyph, words, warn, ask, cx)
            })
            .collect()
    }

    /// Where a link leads, before it is followed. One that pretends is warned about and not
    /// opened by the first button.
    pub(super) fn link_sheet(link: String, cx: &mut Context<Self>) -> (String, Vec<AnyElement>) {
        let target = LinkTarget::of(&link);
        let warn = target.real_host.is_some();
        let colors = theme::current(cx).colors.clone();
        let color = if warn { colors.bad } else { colors.text };
        let place = div()
            .id("link-target")
            .test_support()
            .mx(px(4.))
            .px(px(16.))
            .py(px(14.))
            .rounded(px(18.))
            .bg(colors.control)
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(icon(if warn { "warn" } else { "external" }, color).size(px(20.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(sp(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(color)
                            .child(headline(&link, &target)),
                    ),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_size(sp(14.))
                    .text_color(colors.muted)
                    .line_clamp(4)
                    .child(target.address.clone()),
            )
            .into_any_element();
        let mut lines = vec![place];
        if warn {
            let why = div()
                .px(px(14.))
                .pt(px(12.))
                .text_size(sp(16.))
                .child(strings::PHONE_LINK_PRETENDS.get());
            lines.push(why.into_any_element());
        }
        lines.push(Self::link_buttons(link, warn, cx));
        let title = if warn {
            strings::LINK_REALLY_LEADS
        } else {
            strings::PHONE_OPEN_LINK
        };
        (title.get().into(), lines)
    }

    fn link_buttons(link: String, warn: bool, cx: &mut Context<Self>) -> AnyElement {
        let address = link.clone();
        let follow = Self::tap(cx, move |this, _, cx| {
            this.nav.sheet = None;
            cx.open_url(&link);
            this.changed(cx);
        });
        let buttons = if warn {
            let close = Self::go(cx, |nav| nav.sheet = None);
            vec![
                wide_button("link-stay", None, strings::PHONE_DONT_OPEN, true, close, cx),
                wide_button(
                    "link-open",
                    None,
                    strings::PHONE_OPEN_ANYWAY,
                    false,
                    follow,
                    cx,
                ),
            ]
        } else {
            let copy = Self::tap(cx, move |this, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(address.clone()));
                this.nav.sheet = None;
                this.say(strings::PHONE_COPIED.get(), cx);
                this.changed(cx);
            });
            vec![
                wide_button("link-copy", None, strings::COPY, false, copy, cx),
                wide_button(
                    "link-open",
                    None,
                    strings::PHONE_IN_BROWSER,
                    true,
                    follow,
                    cx,
                ),
            ]
        };
        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(8.))
            .pt(px(14.))
            .children(buttons)
            .into_any_element()
    }
}
