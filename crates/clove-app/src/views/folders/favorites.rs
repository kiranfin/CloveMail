//! The folders the user put at the top of the side panel, from all addresses.

use clove_core::mail::{Account, AddressColor, every_row};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{Line, RowKey, Shell, lines::Sign, lines::tree_folder};
use crate::components::{GUTTER, NavEntry, Scrolled, address_color, icon};

/// How high they get before they scroll, so that the addresses keep their room.
const ROOM: f32 = 200.;

impl Shell {
    /// The lines of the favorites, in the order they were added.
    fn favorite_lines(&self, cx: &Context<Self>) -> Vec<Line> {
        let accounts = self.book.accounts();
        let several = accounts.len() > 1;
        let mut lines: Vec<(u32, Line)> = accounts
            .iter()
            .flat_map(|account| self.favorites_of(account, several, cx))
            .collect();
        lines.sort_by_key(|(place, _)| *place);
        lines.into_iter().map(|(_, line)| line).collect()
    }

    fn favorites_of(&self, of: &Account, several: bool, cx: &Context<Self>) -> Vec<(u32, Line)> {
        let folders = self.inbox.read(cx).folders(of.id);
        if folders.iter().all(|folder| folder.favorite.is_none()) {
            return Vec::new();
        }
        let tree: Vec<_> = folders
            .iter()
            .map(|folder| tree_folder(folder, self.inbox.read(cx).folder_unread(folder.id)))
            .collect();
        // All of them open, so that each counts only its own unread mails.
        let rows = every_row(&tree).into_iter();
        rows.filter_map(|row| {
            let id = row.id?;
            let place = folders.iter().find(|folder| folder.id == id)?.favorite?;
            let mut line = self.folder_line(of.id, of.settings.color, row, cx);
            line.key = RowKey::Favorite(id);
            line.depth = 0;
            line.open = None;
            line.detail = several.then(|| of.settings.name.clone().into());
            Some((place, line))
        })
        .collect()
    }

    /// The favorites, `None` while there are none.
    pub(in crate::views) fn favorite_list(
        &self,
        narrow: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let lines = self.favorite_lines(cx);
        if lines.is_empty() {
            return None;
        }
        let entries = lines.iter().map(|line| Self::favorite(line, narrow, cx));
        let column = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pr(px(GUTTER))
            .children(entries.collect::<Vec<_>>());
        let scrolled = Scrolled::column("favorite-scroll", column)
            .max_h(px(ROOM))
            // The bar lies in the gap beside the panel, as the one of the addresses does.
            .mr(px(-GUTTER));
        let list = div()
            .id("favorite-list")
            .test_support()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .child(scrolled);
        Some(list.into_any_element())
    }

    fn favorite(line: &Line, narrow: bool, cx: &mut Context<Self>) -> NavEntry {
        // Every favorite is a folder, and those have this sign.
        let (glyph, color) = match line.sign {
            Sign::Folder(glyph, color) => (glyph, color),
            _ => ("folder", AddressColor::default()),
        };
        let glyph = icon(glyph, address_color(color, cx));
        let clicked = line.clone();
        let show = cx.listener(move |this: &mut Self, _, window: &mut Window, cx| {
            this.activate(&clicked, window, cx);
        });
        let id = ("favorite", line.number);
        let entry = NavEntry::new(id, glyph, line.label.clone(), show);
        Self::for_folder(entry, line, cx)
            .detail(line.detail.clone())
            .count(line.count)
            .current(line.current)
            .icon_only(narrow)
    }
}
