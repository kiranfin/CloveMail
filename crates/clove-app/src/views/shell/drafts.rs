//! The page of drafts in the window, and what it asks for.

use std::{path::PathBuf, sync::Arc};

use gpui_kit::{AppContext as _, Context, Entity, Window};

use super::Shell;
use crate::{
    services::Servers,
    views::drafts::{Asked, Drafts},
};

impl Shell {
    /// The drafts, which the window opens and throws away for them.
    pub(super) fn make_drafts(
        database: PathBuf,
        servers: &Arc<dyn Servers>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Drafts> {
        let servers = Arc::clone(servers);
        let drafts = cx.new(|cx| Drafts::new(database, servers, cx));
        // The side panel shows their number.
        cx.observe(&drafts, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(
            &drafts,
            window,
            |this, _, asked: &Asked, window, cx| match asked {
                Asked::Open(id) => this.open_draft(*id, window, cx),
                Asked::Take(listed) => this.open_server_draft(listed.clone(), window, cx),
                Asked::Discard(id) => this.ask_discard(*id, window, cx),
                Asked::DiscardThere(account, copy) => {
                    this.ask_discard_listed(*account, *copy, window, cx);
                }
            },
        )
        .detach();
        drafts
    }
}
