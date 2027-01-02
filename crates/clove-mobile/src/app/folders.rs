//! The folders of an address in the side panel, and the plain lines below them.

use clove_ui::{
    components::{
        icon,
        phone::{FolderTile, Tap, folder_tiles, on_long_press, sp},
    },
    theme,
};
use gpui_kit::{
    AnyElement, Context, FontWeight, IntoElement as _, ParentElement as _, Rgba, SharedString,
    Styled as _, base::Button, div, px,
};

use clove_core::mail::{AccountId, FolderRole};
use clove_flow::folders::{folder_glyph, folder_label, folder_title};

use super::{
    Phone,
    list::TILES,
    mails::{number, part},
};
use crate::nav::{Page, Sheet};

impl Phone {
    /// The six standard folders of an address as tiles, its own ones as a list.
    pub(super) fn folders(
        &self,
        id: AccountId,
        tint: Rgba,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let account = id.0;
        let known = self.shelf.folders.get(&id).map_or(&[][..], Vec::as_slice);
        let tiles = TILES
            .into_iter()
            .map(|role| {
                let label = folder_label(Some(role), "");
                let folder = known.iter().find(|one| one.role == Some(role));
                let on_tap = match (role, folder.map(|folder| folder.id.0)) {
                    (FolderRole::Inbox, _) => {
                        Self::go(cx, move |nav| nav.switch_to(Page::Inbox(Some(account))))
                    }
                    // Drafts are written from a later version on.
                    (FolderRole::Drafts, _) | (_, None) => Self::not_yet(cx),
                    (_, Some(folder)) => Self::go(cx, move |nav| {
                        nav.open(Page::Folder { account, folder });
                    }),
                };
                let count = if role == FolderRole::Inbox {
                    self.unread(Some(id))
                } else {
                    0
                };
                let name = label.to_string();
                FolderTile {
                    glyph: folder_glyph(Some(role)),
                    label,
                    count: number(count),
                    on_tap,
                    on_menu: Self::go(cx, move |nav| {
                        nav.sheet = Some(Sheet::About(name.clone()));
                    }),
                }
            })
            .collect();
        let grid = div()
            .pl(px(4.))
            .py(px(4.))
            .child(folder_tiles(tiles, tint, cx))
            .into_any_element();
        let mut lines = vec![grid];
        let own = known
            .iter()
            .filter(|folder| folder.role.is_none() && !folder.hidden && folder.selectable);
        lines.extend(own.map(|folder| {
            let (name, folder) = (folder_title(folder), folder.id.0);
            Self::folder_line(name, tint, account, folder, cx)
        }));
        lines
    }

    fn folder_line(
        name: SharedString,
        tint: Rgba,
        account: i64,
        folder: i64,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = Self::go(cx, move |nav| nav.open(Page::Folder { account, folder }));
        let title = name.to_string();
        let menu = Self::go(cx, move |nav| {
            nav.sheet = Some(Sheet::About(title.clone()));
        });
        let id = ("own", part(folder));
        let line = Self::line(id, "folder", Some(tint), name, 0, open, cx);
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
