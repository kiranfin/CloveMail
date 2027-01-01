//! Drawing the lines, only those on screen. The whole list is one stop of the keyboard.

use std::{ops::Range, rc::Rc};

use clove_core::mail::{AccountId, FolderId};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, Window,
    base::{TestSupportExt as _, v_virtual_list},
    div,
    prelude::FluentBuilder as _,
    px, size,
};

use super::{Line, RowKey, Shell, Target, lines::Sign};
use crate::{
    components::{
        GUTTER, NAV_ENTRY, NAV_ENTRY_TALL, NavEntry, Scrolled, address_color, address_mark, icon,
        said,
    },
    strings, theme,
    views::inbox::DraggedMails,
};

/// The gap below a line.
const GAP: f32 = 2.;
/// The list the addresses are reordered in; those of folders are never zero.
const ADDRESSES: u64 = 0;
/// The space above an address, which sets it apart from the folders of the one before.
const APART: f32 = 12.;

/// The space above line `at`.
pub(super) fn above(line: &Line, at: usize, narrow: bool) -> f32 {
    let first = at == 0 || !matches!(line.key, RowKey::Address(_));
    if first || narrow { 0. } else { APART }
}

/// Height of a line with the gap below it. An address with a name of its own has two rows.
pub(super) fn height(line: &Line, narrow: bool) -> f32 {
    if line.detail.is_some() && !narrow {
        NAV_ENTRY_TALL + GAP
    } else {
        NAV_ENTRY + GAP
    }
}

impl Shell {
    /// The list of addresses and folders, in the space that is left.
    pub(in crate::views) fn address_list(
        &self,
        narrow: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let lines = Rc::new(self.lines(narrow, cx));
        let focused = self.tree.focus.is_focused(window);
        let cursor = focused.then(|| self.cursor_in(&lines)).flatten();
        let shares = self.shares(&lines, window, cx);
        let full = |line: &Line, at| above(line, at, narrow) + height(line, narrow);
        let heights = lines.iter().zip(&shares).enumerate();
        let heights = heights.map(|(at, (line, share))| size(px(0.), px(full(line, at) * share)));
        let heights = Rc::new(heights.collect());
        let shown = Rc::clone(&lines);
        let draw =
            move |_: &mut Self, range: Range<usize>, _: &mut Window, cx: &mut Context<Self>| {
                let lines = shown.get(range.clone()).unwrap_or_default();
                let lines = lines.iter().zip(range);
                lines
                    .map(|(line, at)| {
                        let row = Self::line(line, narrow, cursor == Some(at), cx);
                        let share = shares.get(at).copied().unwrap_or(1.);
                        let row = div().w_full().pt(px(above(line, at, narrow))).child(row);
                        row.when(share < 1., |row| {
                            let full = above(line, at, narrow) + height(line, narrow);
                            row.h(px(full * share)).overflow_hidden().opacity(share)
                        })
                    })
                    .collect::<Vec<_>>()
            };
        let list = v_virtual_list(cx.entity(), "folder-rows", heights, draw)
            .track_scroll(&self.tree.scroll);
        let list = div().flex_1().min_h_0().pr(px(GUTTER)).child(list);
        let list = Scrolled::around("folder-scroll", list, &self.tree.scroll)
            .flex_1()
            .min_h_0()
            // The bar lies in the gap beside the panel, so that the lines keep their width.
            .mr(px(-GUTTER));
        div()
            .id("folder-list")
            .test_support()
            .track_focus(&self.tree.focus)
            .on_key_down(cx.listener(move |this: &mut Self, event, window, cx| {
                this.on_folder_key(event, &lines, window, cx);
            }))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(list)
            .into_any_element()
    }

    /// The line the keyboard is on: the last one it was on, else the current one.
    pub(super) fn cursor_in(&self, lines: &[Line]) -> Option<usize> {
        let last = self.tree.cursor.as_ref();
        let found = last.and_then(|key| lines.iter().position(|line| line.key == *key));
        let current = || lines.iter().position(|line| line.current);
        found.or_else(current).or((!lines.is_empty()).then_some(0))
    }

    fn line(line: &Line, narrow: bool, cursor: bool, cx: &mut Context<Self>) -> AnyElement {
        let row = div().h(px(height(line, narrow))).w_full();
        if matches!(line.target, Target::Nothing) {
            let muted = theme::current(cx).colors.muted;
            let note = said(line.label.to_string())
                .id(("folder-note", line.number))
                .test_support()
                .pl(px(28.))
                .py(px(5.))
                .truncate()
                .text_color(muted);
            return row.child(note).into_any_element();
        }
        row.child(Self::entry(line, narrow, cursor, cx))
            .into_any_element()
    }

    fn entry(line: &Line, narrow: bool, cursor: bool, cx: &mut Context<Self>) -> NavEntry {
        let muted = theme::current(cx).colors.muted;
        let (clicked, toggled) = (line.clone(), line.key.clone());
        let show = cx.listener(move |this: &mut Self, _, window: &mut Window, cx| {
            // The arrow keys go on from where the click was.
            this.tree.focus.focus(window, cx);
            this.activate(&clicked, window, cx);
        });
        let number = line.number;
        let entry = match &line.sign {
            Sign::Address(account, expired, at) => {
                let settings = &account.settings;
                let mark = address_mark(settings.symbol, settings.color, cx);
                let id = account.id;
                let shell = cx.entity().downgrade();
                let moved = shell.clone();
                NavEntry::new(("address", number), mark, line.label.clone(), show)
                    .detail(line.detail.clone())
                    .mark(expired.then_some(strings::EXPIRED_MARK))
                    .on_menu(move |position, window, cx| {
                        // The window is closing if the shell is gone.
                        let _ = shell.update(cx, |this, cx| {
                            this.open_address_menu(id, position, window, cx);
                        });
                    })
                    .reorders((ADDRESSES, *at, number), move |key, window, cx| {
                        let from = AccountId(i64::try_from(key).unwrap_or_default());
                        // The window is closing if the shell is gone.
                        let _ = moved.update(cx, |this, cx| {
                            this.move_address(from, id, window, cx);
                        });
                    })
            }
            Sign::Folder(glyph, color) => {
                let glyph = icon(glyph, address_color(*color, cx));
                let entry = NavEntry::new(("folder", number), glyph, line.label.clone(), show);
                Self::movable(entry, line, cx)
            }
            Sign::New => {
                let id = ("folder-new", number);
                NavEntry::new(id, icon("plus", muted), line.label.clone(), show)
            }
            Sign::None => NavEntry::new(("folder", number), icon("folder", muted), "", show),
        };
        let fold = line.open.map(|open| {
            let toggle = cx.listener(move |this: &mut Self, _, _, cx| this.toggle(&toggled, cx));
            (open, toggle)
        });
        let entry = match fold {
            Some((open, toggle)) => entry.fold(open, toggle),
            None => entry,
        };
        let entry = Self::for_folder(entry, line, cx);
        entry
            .count(line.count)
            .current(line.current)
            .depth(line.depth)
            .icon_only(narrow)
            .listed(cursor)
    }

    /// Lets a folder be dragged to another place among those beside it.
    fn movable(entry: NavEntry, line: &Line, cx: &mut Context<Self>) -> NavEntry {
        let (Some((account, id)), Some((list, at))) = (line.folder, line.beside) else {
            return entry;
        };
        let shell = cx.entity().downgrade();
        entry.reorders((list, at, line.number), move |key, window, cx| {
            let from = FolderId(i64::try_from(key).unwrap_or_default());
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| {
                this.move_folder(account, from, id, window, cx);
            });
        })
    }

    /// Adds what an entry with a folder does: its menu, and taking dropped mails.
    pub(super) fn for_folder(entry: NavEntry, line: &Line, cx: &mut Context<Self>) -> NavEntry {
        let shell = cx.entity().downgrade();
        let entry = match line.folder {
            Some((account, id)) => {
                let shell = shell.clone();
                entry.on_menu(move |position, window, cx| {
                    // The window is closing if the shell is gone.
                    let _ = shell.update(cx, |this, cx| {
                        this.open_folder_menu(account, id, position, window, cx);
                    });
                })
            }
            None => entry,
        };
        match line.takes {
            Some((account, id)) => entry.takes(
                move |mails: &DraggedMails| mails.account == Some(account),
                move |mails: &DraggedMails, _, cx| {
                    // The window is closing if the shell is gone.
                    let _ = shell.update(cx, |this, cx| this.move_to(&mails.keys, id, cx));
                },
            ),
            None => entry,
        }
    }
}
