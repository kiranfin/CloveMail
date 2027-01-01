//! Moving through the addresses and folders with the keyboard.

use gpui_kit::{Context, KeyDownEvent, ScrollHandle, ScrollStrategy, Window, point, px};

use super::{
    Line, Shell, Target,
    draw::{above, height},
};
use crate::{
    shortcuts::{self, Does, Place as Keys},
    views::shell::{FolderTask, Step},
};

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
    /// F2 renames the folder the keys are on, and Delete asks about deleting it.
    fn on_edit_key(
        &mut self,
        does: Does,
        line: &Line,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let task = match does {
            Does::RenameFolder => FolderTask::Rename,
            _ => FolderTask::Delete,
        };
        if let Some((account, id)) = line.folder {
            self.folder_task(task, account, Some(id), window, cx);
        }
    }

    /// The menu of line `at`, beside it.
    fn open_line_menu(
        &mut self,
        lines: &[Line],
        at: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let narrow = self.settings().sidebar_narrow;
        let line = &lines[at];
        let before = lines[..at].iter().enumerate();
        let before: f32 = before
            .map(|(at, line)| above(line, at, narrow) + height(line, narrow))
            .sum();
        let scroll: &ScrollHandle = self.tree.scroll.as_ref();
        let (list, moved) = (scroll.bounds(), scroll.offset().y);
        let below = px(before + above(line, at, narrow) + height(line, narrow) / 2.) + moved;
        let position = point(
            list.left() + px(24.),
            (list.top() + below).max(list.top()).min(list.bottom()),
        );
        // The inbox line leads to the address too, but it has the menu of its folder.
        match (&line.target, line.folder) {
            (_, Some((account, id))) => {
                self.open_folder_menu(account, id, position, window, cx);
            }
            (Target::Address(account), None) => {
                self.open_address_menu(*account, position, window, cx);
            }
            _ => {}
        }
    }

    pub(super) fn on_folder_key(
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
        match shortcuts::pressed(Keys::Tree, &event.keystroke) {
            Some(Does::Open) => self.activate(line, window, cx),
            Some(does @ (Does::RenameFolder | Does::DeleteFolder)) => {
                self.on_edit_key(does, line, window, cx);
            }
            Some(Does::Menu) => self.open_line_menu(lines, at, window, cx),
            Some(does @ (Does::MoveUp | Does::MoveDown)) => {
                let step = match does {
                    Does::MoveUp => Step::Up,
                    _ => Step::Down,
                };
                // The inbox line stands for its address, which the keys move.
                match (&line.target, line.folder) {
                    (&Target::Address(account), _) => {
                        self.step_address(account, step, window, cx);
                    }
                    (_, Some((account, id))) => self.step_folder(account, id, step, cx),
                    _ => {}
                }
            }
            Some(Does::Step) => {
                let to = match key {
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
                    _ => target(key, at, lines.len()),
                };
                if let Some(to) = to {
                    self.tree.cursor = Some(lines[to].key.clone());
                    self.tree.scroll.scroll_to_item(to, ScrollStrategy::Nearest);
                }
            }
            _ => return,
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
