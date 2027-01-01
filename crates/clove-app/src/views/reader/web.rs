//! The pictures of a mail that lie on a server: fetched after a click, or at once if the
//! settings say so.

use std::{rc::Rc, sync::Arc};

use gpui_kit::{AppContext as _, Context};

use super::{Reader, SpamState, State};
use crate::{autoloading, components::picture_of};

/// What there is of the pictures from the web.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Web {
    Blocked,
    Fetching,
    Fetched,
}

impl Reader {
    /// Fetches without a click if the user wants that. Never for what is or looks like spam.
    pub(super) fn load_if_wanted(&mut self, cx: &mut Context<Self>) {
        let State::Ready(opened) = &self.state else {
            return;
        };
        let waiting = opened.web == Web::Blocked && opened.document.remote_pictures > 0;
        if waiting && self.spam == SpamState::Clean && autoloading::get(cx) {
            self.load_pictures(cx);
        }
    }

    /// Fetches the pictures from the web, which the user asked for.
    pub(super) fn load_pictures(&mut self, cx: &mut Context<Self>) {
        let State::Ready(opened) = &mut self.state else {
            return;
        };
        opened.web = Web::Fetching;
        let addresses = opened.document.remote_sources();
        let servers = Arc::clone(&self.servers);
        let asked = self.asked;
        cx.spawn(async move |reader, cx| {
            let arrived = cx.background_spawn(async move { servers.pictures(&addresses) });
            let arrived = arrived.await;
            let _ = reader.update(cx, |this, cx| this.take_pictures(asked, arrived, cx));
        })
        .detach();
        cx.notify();
    }

    fn take_pictures(
        &mut self,
        asked: u64,
        arrived: Vec<clove_sync::WebPicture>,
        cx: &mut Context<Self>,
    ) {
        let State::Ready(opened) = &mut self.state else {
            return;
        };
        if self.asked != asked {
            return;
        }
        let shown = arrived.into_iter();
        let shown = shown.filter_map(|(address, data)| Some((address, picture_of(&data)?)));
        Rc::make_mut(&mut opened.attached).extend(shown);
        opened.web = Web::Fetched;
        cx.notify();
    }
}
