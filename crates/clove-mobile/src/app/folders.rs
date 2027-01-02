//! The folders of an address in the side panel, and the plain lines below them.

use clove_ui::{
    components::{
        icon,
        phone::{FolderTile, Tap, folder_tiles, on_long_press, sp},
    },
    strings, theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement as _, ParentElement as _, Rgba, SharedString,
    Styled as _, base::Button, div, px,
};

use super::{
    Phone,
    mails::{color, number},
};
use crate::{
    nav::{Page, Sheet},
    sample,
};

impl Phone {
    /// The six folders of every address as tiles, the own ones of the first as a list.
    pub(super) fn folders(&self, at: usize, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let all = [
            ("inbox", strings::FOLDER_INBOX, None),
            ("compose", strings::DRAFTS, None),
            ("sent", strings::FOLDER_SENT, None),
            ("archive", strings::FOLDER_ARCHIVE, Some(sample::ARCHIVE)),
            ("spam", strings::FOLDER_SPAM, None),
            ("trash", strings::FOLDER_TRASH, Some(sample::TRASH)),
        ];
        let tiles = all
            .into_iter()
            .map(|(glyph, label, folder)| {
                let on_tap = match (glyph, folder) {
                    ("inbox", _) => Self::go(cx, move |nav| nav.switch_to(Page::Inbox(Some(at)))),
                    (_, Some(folder)) => {
                        Self::go(cx, move |nav| nav.open(Page::Folder(folder.to_owned())))
                    }
                    _ => Self::not_yet(cx),
                };
                let count = if glyph == "inbox" {
                    self.unread(Some(at))
                } else {
                    0
                };
                FolderTile {
                    glyph,
                    label: label.into(),
                    count: number(count),
                    on_tap,
                    on_menu: Self::go(cx, move |nav| {
                        nav.sheet = Some(Sheet::About(label.get().to_owned()));
                    }),
                }
            })
            .collect();
        let tint = color(at, cx);
        let grid = div()
            .pl(px(4.))
            .py(px(4.))
            .child(folder_tiles(tiles, tint, cx))
            .into_any_element();
        let mut lines = vec![grid];
        if at == 0 {
            let own = [sample::BILLS, sample::TRAVEL].into_iter().enumerate();
            lines.extend(own.map(|(row, name)| Self::folder_line(("own", row), name, tint, cx)));
        }
        lines
    }

    pub(super) fn folder_line(
        id: (&'static str, usize),
        name: &'static str,
        tint: Rgba,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = Self::go(cx, move |nav| nav.open(Page::Folder(name.to_owned())));
        let menu = Self::go(cx, move |nav| {
            nav.sheet = Some(Sheet::About(name.to_owned()));
        });
        let line = Self::line(id, "folder", Some(tint), name.into(), 0, open, cx);
        div()
            .relative()
            .child(line)
            .child(on_long_press(menu))
            .into_any_element()
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn line(
        id: (&'static str, usize),
        glyph: &'static str,
        tint: Option<Rgba>,
        name: SharedString,
        count: usize,
        on_tap: Tap,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let text = theme::current(cx).colors.text;
        let count = (count > 0).then(|| {
            div()
                .text_size(sp(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(count.to_string())
        });
        Button::new(id)
            .focusable(false)
            .accessibility_label(name.clone())
            .on_click(move |_, window, cx| on_tap(window, cx))
            .w_full()
            .h(px(48.))
            .flex()
            .items_center()
            .justify_start()
            .gap(px(12.))
            .pl(px(8.))
            .pr(px(12.))
            .text_size(sp(16.))
            .child(
                div()
                    .w(px(40.))
                    .flex()
                    .justify_center()
                    .child(icon(glyph, tint.unwrap_or(text)).size(px(21.))),
            )
            .child(div().flex_1().child(name))
            .children(count)
            .into_any_element()
    }
}
