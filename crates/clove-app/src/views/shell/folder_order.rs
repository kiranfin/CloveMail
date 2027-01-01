//! Moving a folder up and down among those beside it, by dragging, its menu or
//! keys. Only the side panel and the lists of folders change.

use clove_core::mail::{AccountId, FolderId, TreeFolder, moved, shown_folders, siblings};
use gpui_kit::{Context, Window};

use super::{Shell, Step, addresses::step_lines};
use crate::{components::MenuLine, views::folders::tree_folder};

impl Shell {
    fn tree_of(&self, account: AccountId, cx: &Context<Self>) -> Vec<TreeFolder> {
        let folders = self.inbox.read(cx).folders(account).iter();
        folders.map(|folder| tree_folder(folder, 0)).collect()
    }

    /// The folder listed above or below `id`, past those that are hidden.
    fn folder_neighbor(
        &self,
        account: AccountId,
        id: FolderId,
        step: Step,
        cx: &Context<Self>,
    ) -> Option<FolderId> {
        let beside = siblings(&shown_folders(&self.tree_of(account, cx)), id);
        let at = beside.iter().position(|&one| one == id)?;
        let to = match step {
            Step::Up => at.checked_sub(1)?,
            Step::Down => at + 1,
        };
        beside.get(to).copied()
    }

    /// "Up" and "down" for the folder `id`, off at the ends.
    pub(super) fn folder_order_lines(
        &self,
        account: AccountId,
        id: FolderId,
        cx: &Context<Self>,
    ) -> [MenuLine; 2] {
        let free = [Step::Up, Step::Down]
            .map(|step| self.folder_neighbor(account, id, step, cx).is_some());
        let shell = cx.entity().downgrade();
        step_lines(&shell, free, move |this, step, _, cx| {
            this.step_folder(account, id, step, cx);
        })
    }

    /// Moves the folder `id` one place.
    pub(crate) fn step_folder(
        &mut self,
        account: AccountId,
        id: FolderId,
        step: Step,
        cx: &mut Context<Self>,
    ) {
        if let Some(other) = self.folder_neighbor(account, id, step, cx) {
            self.order_folder(account, id, other, cx);
        }
    }

    /// Puts the folder `from`, which was dragged, where `to` stands.
    pub(crate) fn move_folder(
        &mut self,
        account: AccountId,
        from: FolderId,
        to: FolderId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.order_folder(account, from, to, cx);
        self.keep_tree_keys(window, cx);
    }

    pub(super) fn order_folder(
        &mut self,
        account: AccountId,
        from: FolderId,
        to: FolderId,
        cx: &mut Context<Self>,
    ) {
        // Hidden ones keep their place among the others.
        let beside = siblings(&self.tree_of(account, cx), from);
        if let Some(order) = moved(beside, from, to) {
            self.change_look(|store| store.order_folders(account, &order), cx);
            cx.notify();
        }
    }
}
