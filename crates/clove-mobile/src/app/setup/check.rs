//! Taking what was typed on a page, asking the server and saving what it takes.

use clove_core::mail::{
    AccountDraft, AccountSettings, EmailAddress, Preset, Provider, SendSettings, Server, SignIn,
    Tls, preset_as, preset_for, sending_server_as,
};
use clove_flow::{
    accounts::{BookError, NewSecret},
    login::try_login,
    trouble::{Field, connect_trouble, draft_trouble, sending_trouble},
};
use clove_sync::{ConnectError, Proof, SecretString};
use clove_ui::strings::{self, Text};
use gpui_kit::{AppContext as _, Context, Window};

use super::{Phone, put, typed};
use crate::nav::{Page, Step};

impl Phone {
    pub(super) fn complain(&mut self, field: Option<Field>, words: Text, cx: &mut Context<Self>) {
        self.setup.trouble = Some((field, words));
        self.setup.sending_failed = false;
        cx.notify();
    }

    /// What is known about the typed address, by the picked provider or by itself.
    fn preset(&self, address: &EmailAddress) -> Preset {
        self.setup.chosen.map_or_else(
            || preset_for(address),
            |provider| preset_as(address, provider),
        )
    }

    /// The provider of the typed address, once it is a whole one.
    pub(super) fn provider(&self, cx: &Context<Self>) -> Option<Provider> {
        let address = EmailAddress::parse(&typed(&self.setup.fields.address, cx)).ok()?;
        Some(match self.preset(&address) {
            Preset::Password { provider, .. } => provider,
            Preset::NeedsMicrosoftLogin => Provider::Microsoft,
        })
    }

    /// Fills in the servers for the typed address and asks for the password.
    pub(super) fn take_address(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed_address = typed(&self.setup.fields.address, cx);
        let Ok(address) = EmailAddress::parse(&typed_address) else {
            self.complain(Some(Field::Address), strings::WRONG_ADDRESS, cx);
            return;
        };
        let twice = self
            .book
            .accounts()
            .iter()
            .any(|account| account.settings.address == address);
        if twice {
            self.complain(Some(Field::Address), strings::ALREADY_ADDED, cx);
            return;
        }
        let Preset::Password { provider, server } = self.preset(&address) else {
            self.complain(Some(Field::Address), strings::PHONE_MICROSOFT_LATER, cx);
            return;
        };
        if provider == Provider::Microsoft {
            self.complain(Some(Field::Address), strings::PHONE_MICROSOFT_LATER, cx);
            return;
        }
        let sending = sending_server_as(&address, provider);
        let fields = &self.setup.fields;
        let [user, host, port, smtp_host, smtp_port] = [
            &fields.user,
            &fields.host,
            &fields.port,
            &fields.smtp_host,
            &fields.smtp_port,
        ]
        .map(Clone::clone);
        put(&user, address.as_str(), window, cx);
        put(&host, &server.host, window, cx);
        put(&port, &server.port.to_string(), window, cx);
        self.setup.tls = server.tls;
        let (name, number, tls) = sending.map_or_else(
            || (String::new(), 587, Tls::StartTls),
            |server| (server.host, server.port, server.tls),
        );
        put(&smtp_host, &name, window, cx);
        put(&smtp_port, &number.to_string(), window, cx);
        self.setup.smtp_tls = tls;
        self.open_step(Step::Password, window, cx);
    }

    pub(super) fn open_step(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.nav.page().clone();
        self.setup.trouble = None;
        self.nav.open(Page::Setup(step));
        self.arrive(&before, window, cx);
    }

    pub(super) fn take_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if typed(&self.setup.fields.password, cx).is_empty() {
            self.complain(Some(Field::Password), strings::NO_PASSWORD, cx);
            return;
        }
        let unknown = self.setup.editing.is_none() && self.provider(cx) == Some(Provider::Other);
        if unknown {
            self.open_step(Step::Server, window, cx);
        } else {
            self.check(window, cx);
        }
    }

    /// The account as the pages describe it, with how it sends.
    fn described(
        &self,
        cx: &Context<Self>,
    ) -> Result<(AccountSettings, SendSettings), (Option<Field>, Text)> {
        if let Some(account) = self.setup.editing.and_then(|id| self.account(id)) {
            let send = self.book.sending(account.id);
            return Ok((account.settings.clone(), send));
        }
        let fields = &self.setup.fields;
        let [address, host, port, user] =
            [&fields.address, &fields.host, &fields.port, &fields.user]
                .map(|state| typed(state, cx));
        let draft = AccountDraft {
            address: &address,
            name: "",
            host: &host,
            port: &port,
            tls: self.setup.tls,
            user: &user,
            sign_in: SignIn::Password,
        };
        let settings = draft
            .settings(self.setup.color, self.setup.symbol)
            .map_err(draft_trouble)?;
        let send = SendSettings {
            server: self.sending_server(cx)?,
            ..SendSettings::default()
        };
        Ok((settings, send))
    }

    /// The typed server for sending, `None` where none is named.
    fn sending_server(&self, cx: &Context<Self>) -> Result<Option<Server>, (Option<Field>, Text)> {
        let host = typed(&self.setup.fields.smtp_host, cx).trim().to_owned();
        if host.is_empty() {
            return Ok(None);
        }
        let port = typed(&self.setup.fields.smtp_port, cx);
        let port = port.trim().parse().ok().filter(|&port| port > 0);
        let server = Server {
            host,
            port: port.ok_or((Some(Field::SmtpPort), strings::WRONG_PORT))?,
            tls: self.setup.smtp_tls,
        };
        server
            .check()
            .map_err(|_| (Some(Field::SmtpHost), strings::WRONG_HOST))?;
        Ok(Some(server))
    }

    /// Logs in with what was typed, and saves it if the servers take it.
    pub(super) fn check(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (settings, send) = match self.described(cx) {
            Ok(described) => described,
            Err((field, words)) => return self.complain(field, words, cx),
        };
        let password: SecretString = typed(&self.setup.fields.password, cx).into();
        window.focus(&self.focus, cx);
        self.setup.trouble = None;
        let servers = self.book.servers();
        self.setup.running = Some(cx.spawn_in(window, async move |this, cx| {
            let (asked, sending) = (settings.clone(), send.server.clone());
            let proof = Proof::Password(password.clone());
            let answer = cx
                .background_spawn(
                    async move { try_login(&*servers, &asked, sending.as_ref(), &proof) },
                )
                .await;
            // The app is closing if the view is gone.
            let _ = this.update_in(cx, |this, window, cx| {
                this.setup.running = None;
                match answer {
                    Ok(()) => this.save_checked(&settings, &send, password, window, cx),
                    Err((error, sending)) => this.refused(error, sending, cx),
                }
            });
        }));
        cx.notify();
    }

    fn refused(&mut self, error: ConnectError, sending: bool, cx: &mut Context<Self>) {
        tracing::info!(%error, sending, "no login");
        let (field, words) = if sending {
            sending_trouble(error)
        } else {
            connect_trouble(error)
        };
        self.complain(field, words, cx);
        self.setup.sending_failed = sending;
    }

    fn save_checked(
        &mut self,
        settings: &AccountSettings,
        send: &SendSettings,
        password: SecretString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editing = self.setup.editing;
        let secret = Some(NewSecret::Password(password));
        if let Err(error) = self.book.save(editing, settings, send, secret) {
            let words = match error {
                BookError::Password => strings::PHONE_VAULT_FAILED,
                BookError::Database => strings::DATABASE_FAILED,
            };
            return self.complain(None, words, cx);
        }
        put(&self.setup.fields.password.clone(), "", window, cx);
        let before = self.nav.page().clone();
        self.nav.leave_setup();
        if editing.is_none() {
            let mut accounts = self.book.accounts().iter();
            let added = accounts.rfind(|a| a.settings.address == settings.address);
            self.setup.added = added.cloned();
            put(&self.setup.fields.name.clone(), "", window, cx);
            self.nav.open(Page::Setup(Step::Name));
        }
        self.arrive(&before, window, cx);
        self.restart(cx);
    }

    /// Takes over the name, sign and color of the address that was just added.
    pub(super) fn take_name(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(mut account) = self.setup.added.take() {
            let name = clove_core::mail::clean_name(&typed(&self.setup.fields.name, cx));
            if !name.is_empty() {
                account.settings.name = name;
            }
            account.settings.color = self.setup.color;
            account.settings.symbol = self.setup.symbol;
            let send = self.book.sending(account.id);
            if self
                .book
                .save(Some(account.id), &account.settings, &send, None)
                .is_err()
            {
                self.say(strings::DATABASE_FAILED.get(), cx);
            }
        }
        let before = self.nav.page().clone();
        self.nav.switch_to(Page::Inbox(None));
        self.arrive(&before, window, cx);
        self.restart(cx);
    }
}
