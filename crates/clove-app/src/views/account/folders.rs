//! The tab of the folders of a saved address: which are shown, which are favorites, and the
//! way to ordering, renaming, deleting and making them.

use clove_core::mail::{
    FolderId, FolderRole, FolderRow, TreeFolder, every_row, shown_folders, siblings,
};
use clove_store::Folder;
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Pixels, Point, Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{AccountDialog, AccountEvent};
use crate::{
    components::{
        ActionButton, ButtonKind, FolderLine, MenuItem, MenuLine, OpenMenu, Segmented, said,
    },
    strings::{self, Text},
    theme,
    views::{
        folders::tree_folder,
        inbox::{folder_glyph, folder_label},
        shell::FolderTask,
    },
};

/// Which part of a saved address is on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Tab {
    #[default]
    Account,
    Folders,
    Rules,
}

/// What was checked and starred and is not saved yet, in the order it was done.
#[derive(Debug, Clone, Default)]
pub(in crate::views) struct Looks {
    pub(in crate::views) hidden: Vec<(FolderId, bool)>,
    pub(in crate::views) favorites: Vec<(FolderId, bool)>,
}

/// Notes the new value of one folder, unless it is the saved one again.
fn note(changes: &mut Vec<(FolderId, bool)>, id: FolderId, value: bool, saved: bool) {
    changes.retain(|(other, _)| *other != id);
    if value != saved {
        changes.push((id, value));
    }
}

fn pending(changes: &[(FolderId, bool)], id: FolderId, saved: bool) -> bool {
    let found = changes.iter().find(|(other, _)| *other == id);
    found.map_or(saved, |&(_, value)| value)
}

/// What the tab knows and keeps.
#[derive(Default)]
pub(super) struct FolderTab {
    pub(super) tab: Tab,
    folders: Vec<Folder>,
    /// Said in place of the list while there is none.
    note: Option<Text>,
    pub(super) looks: Looks,
    menu: Option<OpenMenu>,
}

impl FolderTab {
    /// The tree with everything in it, also what takes no mails, and with what is checked.
    fn tree(&self) -> Vec<TreeFolder> {
        let folders = self.folders.iter();
        folders
            .map(|folder| TreeFolder {
                // Every folder of its own shall have its line.
                selectable: true,
                hidden: pending(&self.looks.hidden, folder.id, folder.hidden),
                ..tree_folder(folder, 0)
            })
            .collect()
    }
}

impl AccountDialog {
    /// Opens the tab of the folders.
    pub(in crate::views) fn show_folders(&mut self, cx: &mut Context<Self>) {
        self.folders.tab = Tab::Folders;
        cx.notify();
    }

    /// Takes in the folders as they are now, and what to say while there are none.
    pub(in crate::views) fn set_folders(
        &mut self,
        folders: Vec<Folder>,
        note: Text,
        cx: &mut Context<Self>,
    ) {
        self.folders.folders = folders;
        self.folders.note = Some(note);
        cx.notify();
    }

    /// The switch between the two parts, for a saved address.
    pub(super) fn tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.editing.as_ref()?;
        let this = cx.entity().downgrade();
        let tabs = [
            (Tab::Account, strings::TAB_ACCOUNT.get()),
            (Tab::Folders, strings::TAB_FOLDERS.get()),
            (Tab::Rules, strings::RULES.get()),
        ];
        let tabs = Segmented::new(
            "account-tabs",
            &tabs,
            self.folders.tab,
            move |tab, _, cx| {
                // The dialog is closing if it is gone.
                let _ = this.update(cx, |this, cx| {
                    this.folders.tab = tab;
                    cx.notify();
                });
            },
        );
        Some(div().flex().flex_shrink_0().child(tabs).into_any_element())
    }

    pub(super) fn folders_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let list = div()
            .id("account-folders")
            .test_support()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(2.));
        if self.folders.folders.is_empty() {
            let muted = theme::current(cx).colors.muted;
            let note = self.folders.note.unwrap_or(strings::FOLDERS_LOADING);
            return list
                .child(
                    said(note)
                        .id("account-folders-note")
                        .test_support()
                        .text_color(muted),
                )
                .into_any_element();
        }
        let tree = self.folders.tree();
        let visible: Vec<FolderId> = shown_folders(&tree).iter().map(|f| f.id).collect();
        let lines: Vec<FolderLine> = every_row(&tree)
            .into_iter()
            .map(|row| self.folder_line(&row, &tree, &visible, cx))
            .collect();
        let this = cx.entity().downgrade();
        let new = ActionButton::new(
            "account-new-folder",
            strings::NEW_FOLDER,
            ButtonKind::Secondary,
        )
        .on_click(move |_, _, cx| {
            // The dialog is closing if it is gone.
            let _ = this.update(cx, |_, cx| {
                cx.emit(AccountEvent::Folder(FolderTask::New, None));
            });
        });
        list.children(lines)
            .child(div().flex().pt(px(8.)).child(new))
            .children(self.folders.menu.as_ref().map(OpenMenu::element))
            .into_any_element()
    }

    fn folder_line(
        &self,
        row: &FolderRow,
        tree: &[TreeFolder],
        visible: &[FolderId],
        cx: &mut Context<Self>,
    ) -> FolderLine {
        let label = folder_label(row.role, &row.label);
        let folder = row
            .id
            .and_then(|id| self.folders.folders.iter().find(|f| f.id == id));
        let Some(folder) = folder else {
            // A level that only holds others has nothing to decide.
            let number = u64::try_from(row.path.len()).unwrap_or_default() | 1 << 62;
            return FolderLine::new(number, folder_glyph(row.role), label).depth(row.depth);
        };
        let id = folder.id;
        let number = u64::try_from(id.0).unwrap_or_default();
        let hidden = tree.iter().any(|f| f.id == id && f.hidden);
        let shown = visible.contains(&id);
        let favorite = pending(&self.folders.looks.favorites, id, folder.favorite.is_some());
        // The inbox always shows, and what lies below a hidden one follows that.
        let fixed = folder.role == Some(FolderRole::Inbox) || (!shown && !hidden);
        let saved = folder.hidden;
        let toggle = cx.listener(move |this: &mut Self, _, _, cx| {
            note(&mut this.folders.looks.hidden, id, !hidden, saved);
            cx.notify();
        });
        let line = FolderLine::new(number, folder_glyph(row.role), label)
            .depth(row.depth)
            .shows(shown, (!fixed).then_some(toggle));
        let line = if folder.selectable {
            let saved = folder.favorite.is_some();
            line.star(
                favorite,
                cx.listener(move |this: &mut Self, _, _, cx| {
                    note(&mut this.folders.looks.favorites, id, !favorite, saved);
                    cx.notify();
                }),
            )
        } else {
            line
        };
        let line = reordering(line, tree, id, cx);
        let this = cx.entity().downgrade();
        let own = folder.role.is_none();
        line.menu(move |position, window, cx| {
            // The dialog is closing if it is gone.
            let _ = this.update(cx, |this, cx| {
                this.open_line_menu(id, own, position, window, cx);
            });
        })
    }

    fn open_line_menu(
        &mut self,
        id: FolderId,
        own: bool,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let this = cx.entity().downgrade();
        let item = |label: Text, task: FolderTask| {
            let this = this.clone();
            MenuLine::Item(MenuItem::new(label, move |_, cx| {
                // The dialog is closing if it is gone.
                let _ = this.update(cx, |_, cx| {
                    cx.emit(AccountEvent::Folder(task, Some(id)));
                });
            }))
        };
        let mut lines = vec![item(strings::NEW_SUBFOLDER, FolderTask::NewBelow)];
        if own {
            lines.push(item(strings::RENAME_FOLDER, FolderTask::Rename));
        }
        lines.push(MenuLine::Separator);
        lines.extend(self.order_items(id, cx));
        if own {
            lines.push(MenuLine::Separator);
            lines.push(item(strings::DELETE_FOLDER, FolderTask::Delete));
        }
        let closed = |this: &mut Self, cx: &mut Context<Self>| {
            this.folders.menu = None;
            cx.notify();
        };
        let menu = OpenMenu::new(lines, Some(position), closed, window, cx);
        self.folders.menu = Some(menu);
        cx.notify();
    }
}

/// The folders listed above and below `id`, among those beside it.
fn neighbors(beside: &[FolderId], id: FolderId) -> [Option<FolderId>; 2] {
    let at = beside.iter().position(|&one| one == id);
    let above = at.and_then(|at| beside.get(at.checked_sub(1)?).copied());
    let below = at.and_then(|at| beside.get(at + 1).copied());
    [above, below]
}

/// Puts the arrows on the line of the folder `id` and lets it be dragged among those beside it.
fn reordering(
    line: FolderLine,
    tree: &[TreeFolder],
    id: FolderId,
    cx: &mut Context<AccountDialog>,
) -> FolderLine {
    let beside = siblings(tree, id);
    let (Some(first), Some(at)) = (beside.first(), beside.iter().position(|&one| one == id)) else {
        return line;
    };
    let [up, down] = neighbors(&beside, id).map(|to| {
        to.map(|to| {
            cx.listener(move |_: &mut AccountDialog, _: &ClickEvent, _, cx| {
                cx.emit(AccountEvent::Order(id, to));
            })
        })
    });
    let number = |id: FolderId| u64::try_from(id.0).unwrap_or_default();
    let this = cx.entity().downgrade();
    line.arrows(up, down)
        .reorders((number(*first), at, number(id)), move |key, _, cx| {
            let from = FolderId(i64::try_from(key).unwrap_or_default());
            // The dialog is closing if it is gone.
            let _ = this.update(cx, |_, cx| cx.emit(AccountEvent::Order(from, id)));
        })
}

impl AccountDialog {
    /// "Up" and "down" for the folder `id`, off at the ends.
    fn order_items(&self, id: FolderId, cx: &Context<Self>) -> [MenuLine; 2] {
        let [above, below] = neighbors(&siblings(&self.folders.tree(), id), id);
        [(strings::MOVE_UP, above), (strings::MOVE_DOWN, below)].map(|(label, to)| {
            let this = cx.entity().downgrade();
            let item = MenuItem::new(label, move |_, cx| {
                let Some(to) = to else {
                    return;
                };
                // The dialog is closing if it is gone.
                let _ = this.update(cx, |_, cx| cx.emit(AccountEvent::Order(id, to)));
            });
            MenuLine::Item(item.enabled(to.is_some()))
        })
    }
}
