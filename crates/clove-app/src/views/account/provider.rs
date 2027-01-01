//! Whose servers the address is with: found from the address, or picked by the user.

use clove_core::mail::{
    AccountSettings, EmailAddress, Preset, Provider, preset_as, preset_for, provider_of,
    sending_server, sending_server_as,
};
use gpui_kit::{AnyElement, Context, IntoElement as _, Window};

use super::{AccountDialog, microsoft::Microsoft, put, text};
use crate::{
    components::{
        MessageKind, PickGrid, Tile, form_block, message, provider_mark, said, with_note,
    },
    strings,
};

/// The providers that can be picked, in the order of their tiles, behind "automatic".
const PICKABLE: [Provider; 8] = [
    Provider::Gmail,
    Provider::Microsoft,
    Provider::Gmx,
    Provider::WebDe,
    Provider::ICloud,
    Provider::Yahoo,
    Provider::TOnline,
    Provider::Other,
];

/// What is picked among the tiles.
pub(super) struct ProviderPick {
    /// `None` finds it from the address.
    chosen: Option<Provider>,
}

impl ProviderPick {
    pub(super) fn new(chosen: Option<Provider>) -> Self {
        Self { chosen }
    }

    /// What is picked for a saved account: nothing of its own as long as its address
    /// says the same.
    pub(super) fn of_saved(settings: &AccountSettings) -> Option<Provider> {
        let found = provider_of(settings);
        let detected = match preset_for(&settings.address) {
            Preset::Password { provider, .. } => provider,
            Preset::NeedsMicrosoftLogin => Provider::Microsoft,
        };
        (found != detected).then_some(found)
    }

    pub(super) fn picked(&self, provider: Provider) -> bool {
        self.chosen == Some(provider)
    }

    fn preset(&self, address: &EmailAddress) -> Preset {
        self.chosen.map_or_else(
            || preset_for(address),
            |provider| preset_as(address, provider),
        )
    }
}

impl AccountDialog {
    fn typed_address(&self, cx: &Context<Self>) -> Option<EmailAddress> {
        EmailAddress::parse(&text(&self.fields.address, cx)).ok()
    }

    /// What is known about the typed address at its provider.
    pub(super) fn preset(&self, cx: &Context<Self>) -> Option<Preset> {
        self.typed_address(cx)
            .map(|address| self.provider.preset(&address))
    }

    /// Server fields are folded away as long as they are known to be right.
    pub(super) fn server_shown(&self, cx: &Context<Self>) -> bool {
        let guessed = matches!(
            self.preset(cx),
            Some(Preset::Password {
                provider: Provider::Other,
                ..
            })
        );
        !self.uses_microsoft(cx) && self.server_open.unwrap_or(guessed)
    }

    /// Fills in the servers and the user name for the address, where the user has not.
    pub(super) fn follow_preset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(address) = self.typed_address(cx) else {
            return;
        };
        if !self.own_user {
            put(&self.fields.user.clone(), address.as_str(), window, cx);
        }
        let sending = self.provider.chosen.map_or_else(
            || sending_server(&address),
            |provider| sending_server_as(&address, provider),
        );
        self.follow_sending_preset(sending.as_ref(), window, cx);
        let Preset::Password { server, .. } = self.provider.preset(&address) else {
            return;
        };
        if !self.own_server {
            self.tls = server.tls;
            put(&self.fields.host.clone(), &server.host, window, cx);
            let port = server.port.to_string();
            put(&self.fields.port.clone(), &port, window, cx);
        }
    }

    /// Takes over a pick, which fills in both servers, also over typed ones.
    pub(super) fn choose_provider(
        &mut self,
        provider: Option<Provider>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if provider == self.provider.chosen {
            return;
        }
        self.provider.chosen = provider;
        self.running = None;
        self.trouble = None;
        self.server_open = None;
        // Another provider needs another login.
        self.microsoft = Microsoft {
            by_graph: self.microsoft.by_graph,
            ..Default::default()
        };
        self.own_server = false;
        self.leave_sending_to_preset();
        self.follow_preset(window, cx);
        cx.notify();
    }

    /// The way to the Microsoft login for an address that does not say it by itself.
    pub(super) fn pick_microsoft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.choose_provider(Some(Provider::Microsoft), window, cx);
    }

    /// The tiles, and below them what was found if that is what is chosen.
    pub(super) fn provider_row(&self, cx: &Context<Self>) -> AnyElement {
        let row = form_block(strings::PROVIDER, self.provider_grid(cx));
        let found = self
            .typed_address(cx)
            .filter(|_| self.provider.chosen.is_none());
        let found = found.map(|address| match preset_for(&address) {
            Preset::NeedsMicrosoftLogin => recognized(Provider::Microsoft),
            Preset::Password { provider, .. } => recognized(provider),
        });
        with_note(row, found.map(Into::into), cx)
    }

    fn provider_grid(&self, cx: &Context<Self>) -> PickGrid {
        let options: Vec<Option<Provider>> =
            std::iter::once(None).chain(PICKABLE.map(Some)).collect();
        let tiles = options
            .iter()
            .map(|&one| Tile {
                label: one
                    .map_or(strings::PROVIDER_AUTOMATIC, strings::provider_name)
                    .get()
                    .into(),
                picture: provider_mark(one, cx),
            })
            .collect();
        let chosen = options.iter().position(|one| *one == self.provider.chosen);
        let this = cx.entity().downgrade();
        PickGrid::new(
            "account-provider",
            tiles,
            chosen.unwrap_or_default(),
            move |at, window, cx| {
                let picked = options.get(at).copied().flatten();
                // The dialog is closing if it is gone.
                let _ = this.update(cx, |this, cx| this.choose_provider(picked, window, cx));
            },
        )
    }

    /// What the provider of the typed address needs, if anything.
    pub(super) fn help(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.uses_microsoft(cx) {
            return Some(self.microsoft_help(cx));
        }
        let Preset::Password { provider, .. } = self.preset(cx)? else {
            return None;
        };
        let (heading, detail) = strings::provider_help(provider)?;
        let detail = said(detail).into_any_element();
        Some(message(MessageKind::Question, heading, vec![detail], cx).into_any_element())
    }
}

/// What "automatic" says it found.
fn recognized(provider: Provider) -> String {
    if provider == Provider::Other {
        return strings::NOT_RECOGNIZED.get().to_owned();
    }
    let name = strings::provider_name(provider);
    format!("{} {name}", strings::RECOGNIZED)
}
