//! What can be done with a folder from the side panel: its menu, the dialogs and the use.

use clove_core::mail::{AccountId, FolderId, FolderRole};
use clove_store::{Folder, MailStore};
use gpui_kit::{AppContext as _, Context, Pixels, Point, WeakEntity, Window};

use super::{Shell, menus::on_shell};
use crate::{
    components::{MenuItem, MenuLine, OpenMenu},
    strings,
    views::folder_dialog::{Closed, FolderDialog, Task},
};

/// The uses the user can give a folder.
const USES: [(FolderRole, strings::Text); 5] = [
    (FolderRole::Drafts, strings::DRAFTS),
    (FolderRole::Sent, strings::FOLDER_SENT),
    (FolderRole::Archive, strings::FOLDER_ARCHIVE),
    (FolderRole::Spam, strings::FOLDER_SPAM),
    (FolderRole::Trash, strings::FOLDER_TRASH),
];

/// What is asked for with a folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FolderTask {
    New,
    NewBelow,
    Rename,
    Delete,
}

impl Shell {
    fn folder_of(&self, account: AccountId, id: FolderId, cx: &Context<Self>) -> Option<Folder> {
        let folders = self.inbox.read(cx).folders(account);
        folders.iter().find(|folder| folder.id == id).cloned()
    }

    /// Whether no folder lies below this one.
    fn childless(&self, account: AccountId, folder: &Folder, cx: &Context<Self>) -> bool {
        let Some(by) = folder.delimiter.as_deref() else {
            return true;
        };
        let start = format!("{}{by}", folder.name);
        let folders = self.inbox.read(cx).folders(account);
        !folders.iter().any(|other| other.name.starts_with(&start))
    }

    /// The dialog for `task` with the folder `id`, or for a new one at the top.
    pub(crate) fn folder_task(
        &mut self,
        task: FolderTask,
        account: AccountId,
        id: Option<FolderId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let folder = id.and_then(|id| self.folder_of(account, id, cx));
        let task = match (task, folder) {
            (FolderTask::New, _) => Task::New { parent: None },
            (FolderTask::NewBelow, parent @ Some(_)) => Task::New { parent },
            // One with a use keeps its name and stays.
            (FolderTask::Rename, Some(folder)) if folder.role.is_none() => Task::Rename { folder },
            (FolderTask::Delete, Some(folder)) if folder.role.is_none() => {
                if !self.childless(account, &folder, cx) {
                    self.tell(strings::HAS_SUBFOLDERS, cx);
                    return;
                }
                let mails = self.mails_in(folder.id);
                Task::Delete { folder, mails }
            }
            _ => return,
        };
        let there = self.inbox.read(cx).folders(account).to_vec();
        let servers = self.book.servers();
        let dialog = cx.new(|cx| FolderDialog::new(servers, account, there, task, window, cx));
        let done = cx.subscribe_in(&dialog, window, |this, _, _: &Closed, window, cx| {
            this.folder_dialog = None;
            this.focus.focus(window, cx);
            this.inform_inbox(cx);
            cx.notify();
        });
        self.folder_dialog = Some((dialog, done));
        cx.notify();
    }

    /// How many mails a folder has, by what the server said and what is here.
    fn mails_in(&self, folder: FolderId) -> usize {
        let count = MailStore::open(&self.database).and_then(|store| {
            let here = store.uids(folder)?.len();
            let there = store
                .folder_status(folder)?
                .map_or(0, |status| status.total);
            Ok(here.max(usize::try_from(there).unwrap_or(0)))
        });
        count
            .inspect_err(|error| tracing::warn!(%error, "the mails of a folder cannot be counted"))
            .unwrap_or(0)
    }

    fn choose_use(
        &mut self,
        account: AccountId,
        id: FolderId,
        role: Option<FolderRole>,
        cx: &mut Context<Self>,
    ) {
        let chosen = MailStore::open(&self.database)
            .and_then(|mut store| store.choose_role(account, id, role));
        if let Err(error) = chosen {
            tracing::warn!(%error, "the use of a folder was not saved");
            self.tell(strings::ACTION_FAILED, cx);
            return;
        }
        self.book.servers().push(account);
        self.inform_inbox(cx);
    }

    fn use_lines(shell: &WeakEntity<Self>, account: AccountId, folder: &Folder) -> Vec<MenuLine> {
        let (id, current) = (folder.id, folder.role);
        let lines = USES.map(|(role, label)| {
            let checked = current == Some(role);
            let pick = on_shell(shell, move |this, _, cx| {
                // Choosing the checked one takes the use back.
                this.choose_use(account, id, (!checked).then_some(role), cx);
            });
            MenuLine::Item(MenuItem::new(label, pick).checked(checked))
        });
        lines.into()
    }

    /// The menu of the right button on a folder.
    pub(crate) fn open_folder_menu(
        &mut self,
        account: AccountId,
        id: FolderId,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = self.folder_of(account, id, cx) else {
            return;
        };
        let shell = cx.entity().downgrade();
        let item = |label: strings::Text, task: FolderTask| {
            let act = on_shell(&shell, move |this, window, cx| {
                this.folder_task(task, account, Some(id), window, cx);
            });
            MenuItem::new(label, act)
        };
        let own = folder.role.is_none();
        let mut lines = vec![MenuLine::Item(item(
            strings::NEW_SUBFOLDER,
            FolderTask::NewBelow,
        ))];
        if own {
            let rename = item(strings::RENAME_FOLDER, FolderTask::Rename);
            lines.push(MenuLine::Item(rename.shortcut(Some("F2".into()))));
        }
        if folder.selectable {
            let uses = Self::use_lines(&shell, account, &folder);
            lines.push(MenuLine::Submenu(strings::USE_AS.into(), uses.into()));
        }
        if own {
            let delete = item(strings::DELETE_FOLDER, FolderTask::Delete)
                .enabled(self.childless(account, &folder, cx))
                .shortcut(Some(strings::DELETE_KEY.into()));
            lines.extend([MenuLine::Separator, MenuLine::Item(delete)]);
        }
        self.focus.focus(window, cx);
        let closed = |this: &mut Self, cx: &mut Context<Self>| {
            this.address_menu = None;
            cx.notify();
        };
        let menu = OpenMenu::new(lines, Some(position), closed, window, cx);
        self.address_menu = Some(menu);
        cx.notify();
    }
}
