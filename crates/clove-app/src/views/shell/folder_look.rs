//! Hiding folders and making them favorites, from their menu. Both are only about what the
//! side panel shows.

use clove_core::mail::{AccountId, FolderRole};
use clove_store::{Folder, MailStore};
use gpui_kit::{Context, WeakEntity};

use super::{Shell, menus::on_shell};
use crate::{
    components::{MenuItem, MenuLine},
    strings,
    views::account::Looks,
};

impl Shell {
    /// The lines of the menu of a folder that change how the side panel shows it. The inbox
    /// cannot be hidden, and a level that takes no mails is no favorite.
    pub(super) fn look_lines(
        shell: &WeakEntity<Self>,
        account: AccountId,
        folder: &Folder,
    ) -> Vec<MenuLine> {
        let (id, favorite, hidden) = (folder.id, folder.favorite.is_some(), folder.hidden);
        let mut lines = Vec::new();
        if folder.selectable {
            let label = if favorite {
                strings::NOT_FAVORITE
            } else {
                strings::AS_FAVORITE
            };
            let act = on_shell(shell, move |this, _, cx| {
                this.change_look(|store| store.set_favorite(account, id, !favorite), cx);
            });
            lines.push(MenuLine::Item(MenuItem::new(label, act)));
        }
        if folder.role != Some(FolderRole::Inbox) {
            let label = if hidden {
                strings::SHOW_FOLDER
            } else {
                strings::HIDE_FOLDER
            };
            let act = on_shell(shell, move |this, _, cx| {
                this.change_look(|store| store.set_hidden(account, id, !hidden), cx);
            });
            lines.push(MenuLine::Item(MenuItem::new(label, act)));
        }
        lines
    }

    /// Saves what was checked and starred in the dialog of an address.
    pub(super) fn save_looks(&mut self, account: AccountId, looks: &Looks, cx: &mut Context<Self>) {
        let change = |store: &mut MailStore| {
            for &(folder, hidden) in &looks.hidden {
                store.set_hidden(account, folder, hidden)?;
            }
            for &(folder, favorite) in &looks.favorites {
                store.set_favorite(account, folder, favorite)?;
            }
            Ok(())
        };
        self.change_look(change, cx);
    }

    pub(super) fn change_look(
        &mut self,
        write: impl FnOnce(&mut MailStore) -> clove_store::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let written = MailStore::open(&self.database).and_then(|mut store| write(&mut store));
        if let Err(error) = written {
            tracing::warn!(%error, "how a folder is shown was not saved");
            self.tell(strings::ACTION_FAILED, cx);
            return;
        }
        self.inform_inbox(cx);
    }
}
