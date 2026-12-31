//! Drawing the lines, only those on screen, and moving through them with the keyboard. The
//! whole list is one stop of the keyboard.

use std::{ops::Range, rc::Rc};

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    ParentElement as _, ScrollStrategy, Styled as _, Window,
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
    views::{inbox::DraggedMails, shell::FolderTask},
};

/// The gap below a line.
const GAP: f32 = 2.;
/// The space above an address, which sets it apart from the folders of the one before.
const APART: f32 = 12.;

/// The space above line `at`.
fn above(line: &Line, at: usize, narrow: bool) -> f32 {
    let first = at == 0 || !matches!(line.key, RowKey::Address(_));
    if first || narrow { 0. } else { APART }
}

/// Height of a line with the gap below it. An address with a name of its own has two rows.
fn height(line: &Line, narrow: bool) -> f32 {
    if line.detail.is_some() && !narrow {
        NAV_ENTRY_TALL + GAP
    } else {
        NAV_ENTRY + GAP
    }
}

/// Where a key leads from line `at`.
fn target(key: &str, at: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let row = match key {
        "up" => at.saturating_sub(1),
        "down" => at + 1,
        "home" => 0,
        "end" => last,
        _ => return None,
    };
    Some(row.min(last))
}

/// The line of the address a folder belongs to, or of the folder above it.
fn parent(lines: &[Line], at: usize) -> Option<usize> {
    let depth = lines.get(at)?.depth;
    lines[..at].iter().rposition(|line| line.depth < depth)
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
    fn cursor_in(&self, lines: &[Line]) -> Option<usize> {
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
            Sign::Address(account, expired) => {
                let settings = &account.settings;
                let mark = address_mark(settings.symbol, settings.color, cx);
                let id = account.id;
                let shell = cx.entity().downgrade();
                NavEntry::new(("address", number), mark, line.label.clone(), show)
                    .detail(line.detail.clone())
                    .mark(expired.then_some(strings::EXPIRED_MARK))
                    .on_menu(move |position, window, cx| {
                        // The window is closing if the shell is gone.
                        let _ = shell.update(cx, |this, cx| {
                            this.open_address_menu(id, position, window, cx);
                        });
                    })
            }
            Sign::Folder(glyph, color) => {
                let glyph = icon(glyph, address_color(*color, cx));
                NavEntry::new(("folder", number), glyph, line.label.clone(), show)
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

    /// Adds what an entry with a folder does: its menu, and taking dropped mails.
    fn for_folder(entry: NavEntry, line: &Line, cx: &mut Context<Self>) -> NavEntry {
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

    /// F2 renames the folder the keys are on, and Delete asks about deleting it.
    fn on_edit_key(
        &mut self,
        key: &str,
        line: &Line,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let task = match key {
            "f2" => FolderTask::Rename,
            "delete" => FolderTask::Delete,
            _ => return false,
        };
        if let Some((account, id)) = line.folder {
            self.folder_task(task, account, Some(id), window, cx);
        }
        true
    }

    fn on_folder_key(
        &mut self,
        event: &KeyDownEvent,
        lines: &[Line],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(at) = self.cursor_in(lines) else {
            return;
        };
        let line = &lines[at];
        let key = event.keystroke.key.as_str();
        if event.keystroke.modifiers.modified() {
            return;
        }
        if self.on_edit_key(key, line, window, cx) {
            cx.stop_propagation();
            return;
        }
        let to = match key {
            "enter" | "space" => {
                self.activate(line, window, cx);
                None
            }
            "right" if line.open == Some(false) => {
                self.toggle(&line.key, cx);
                None
            }
            "left" if line.open == Some(true) => {
                self.toggle(&line.key, cx);
                None
            }
            "right" => target("down", at, lines.len()),
            "left" => parent(lines, at),
            _ => match target(key, at, lines.len()) {
                Some(to) => Some(to),
                None => return,
            },
        };
        if let Some(to) = to {
            self.tree.cursor = Some(lines[to].key.clone());
            self.tree.scroll.scroll_to_item(to, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_through_the_lines_and_stop_at_their_ends() {
        assert_eq!(target("down", 29, 30), Some(29));
        assert_eq!(target("up", 0, 30), Some(0));
        assert_eq!(target("end", 3, 30), Some(29));
        assert_eq!(target("a", 3, 30), None);
        assert_eq!(target("down", 0, 0), None);
    }
}
