//! What happens on "save": the fields are checked, then the server is asked if anything
//! about the login is new.

use clove_core::mail::{AccountDraft, AccountError, AccountSettings, DraftError};
use clove_sync::{ConnectError, SecretString};
use gpui_kit::{AppContext as _, Context};

use super::{AccountDialog, AccountEvent, Field, text};
use crate::strings::{self, Text};

/// Where a wrong input is, and what to say about it.
fn draft_trouble(error: DraftError) -> (Option<Field>, Text) {
    match error {
        DraftError::Address(_) => (Some(Field::Address), strings::WRONG_ADDRESS),
        DraftError::MicrosoftLogin => (Some(Field::Address), strings::MICROSOFT_DETAIL),
        DraftError::Account(error) => account_trouble(error),
    }
}

fn account_trouble(error: AccountError) -> (Option<Field>, Text) {
    match error {
        AccountError::Host => (Some(Field::Host), strings::WRONG_HOST),
        AccountError::Port => (Some(Field::Port), strings::WRONG_PORT),
        AccountError::User => (Some(Field::User), strings::WRONG_USER),
    }
}

/// What to say when the server gave no login.
fn connect_trouble(error: ConnectError) -> (Option<Field>, Text) {
    match error {
        ConnectError::Settings(error) => account_trouble(error),
        ConnectError::Rejected => (Some(Field::Password), connect_text(error)),
        _ => (None, connect_text(error)),
    }
}

/// Why there is no login, in words.
pub(in crate::views) fn connect_text(error: ConnectError) -> Text {
    match error {
        ConnectError::Settings(error) => account_trouble(error).1,
        ConnectError::Unreachable(_) => strings::UNREACHABLE,
        ConnectError::Timeout => strings::TIMEOUT,
        ConnectError::Certificate => strings::CERTIFICATE,
        ConnectError::Tls | ConnectError::NoStartTls => strings::NO_ENCRYPTION,
        ConnectError::Refused => strings::REFUSED,
        ConnectError::Rejected => strings::REJECTED,
        ConnectError::Lost => strings::LOST,
    }
}

/// Whether the server or the login differs from what was saved.
fn login_changed(before: &AccountSettings, now: &AccountSettings) -> bool {
    !before.shares_login(now) || before.server != now.server
}

impl AccountDialog {
    /// The account as the fields describe it right now.
    fn typed(&self, cx: &Context<Self>) -> Result<AccountSettings, DraftError> {
        let fields = &self.fields;
        let [address, name, host, port, user] = [
            &fields.address,
            &fields.name,
            &fields.host,
            &fields.port,
            &fields.user,
        ]
        .map(|state| text(state, cx));
        let draft = AccountDraft {
            address: &address,
            name: &name,
            host: &host,
            port: &port,
            tls: self.tls,
            user: &user,
        };
        draft.settings(self.color, self.symbol)
    }

    /// Whether the server has to be asked before saving.
    pub(super) fn needs_check(&self, cx: &Context<Self>) -> bool {
        let Some(before) = &self.editing else {
            return true;
        };
        !text(&self.fields.password, cx).is_empty()
            || self
                .typed(cx)
                .is_ok_and(|now| login_changed(&before.settings, &now))
    }

    pub(super) fn checking(&self) -> bool {
        self.running.is_some()
    }

    /// Checks what was typed and asks the window to save, after the server agreed.
    pub(super) fn submit(&mut self, cx: &mut Context<Self>) {
        if self.checking() || self.needs_microsoft(cx) {
            return;
        }
        match self.prepare(cx) {
            Ok((settings, None)) => cx.emit(AccountEvent::Save {
                settings: Box::new(settings),
                password: None,
            }),
            Ok((settings, Some(password))) => self.ask_server(settings, password, cx),
            Err((field, said)) => self.complain(field, said, cx),
        }
    }

    /// The settings, and the password to ask the server with if it has to be asked.
    fn prepare(
        &self,
        cx: &Context<Self>,
    ) -> Result<(AccountSettings, Option<SecretString>), (Option<Field>, Text)> {
        let settings = self.typed(cx).map_err(draft_trouble)?;
        let twice = self
            .others
            .iter()
            .any(|other| other.address == settings.address || other.shares_login(&settings));
        if twice {
            return Err((Some(Field::Address), strings::ALREADY_ADDED));
        }
        if !self.needs_check(cx) {
            return Ok((settings, None));
        }
        let password = self.password_for(&settings, cx)?;
        Ok((settings, Some(password)))
    }

    /// What was typed, or else the saved password, which never goes to another server or
    /// user than it was typed for.
    fn password_for(
        &self,
        settings: &AccountSettings,
        cx: &Context<Self>,
    ) -> Result<SecretString, (Option<Field>, Text)> {
        let typed = text(&self.fields.password, cx);
        if !typed.is_empty() {
            return Ok(typed.into());
        }
        let missing = (Some(Field::Password), strings::NO_PASSWORD);
        let before = self.editing.as_ref().ok_or(missing)?;
        if !before.settings.shares_login(settings) {
            return Err(missing);
        }
        let saved = self.servers.password(&before.settings);
        saved
            .map_err(|_| (None, strings::VAULT_FAILED))?
            .ok_or(missing)
    }

    fn ask_server(
        &mut self,
        settings: AccountSettings,
        password: SecretString,
        cx: &mut Context<Self>,
    ) {
        // A password that was not typed is saved already.
        let typed = !text(&self.fields.password, cx).is_empty();
        let servers = self.servers.clone();
        self.trouble = None;
        self.running = Some(cx.spawn(async move |this, cx| {
            let (asked, secret) = (settings.clone(), password.clone());
            let answer = cx
                .background_spawn(async move { servers.check(&asked, &secret) })
                .await;
            // The dialog is gone if it was closed meanwhile; then nothing is to be done.
            let _ = this.update(cx, |this, cx| {
                this.answered(answer, settings, typed.then_some(password), cx);
            });
        }));
        cx.notify();
    }

    fn answered(
        &mut self,
        answer: Result<(), ConnectError>,
        mut settings: AccountSettings,
        password: Option<SecretString>,
        cx: &mut Context<Self>,
    ) {
        self.running = None;
        match answer {
            Ok(()) => {
                // The mark may have been changed while the server was asked.
                settings.color = self.color;
                settings.symbol = self.symbol;
                if let Ok(now) = self.typed(cx) {
                    settings.name = now.name;
                }
                cx.emit(AccountEvent::Save {
                    settings: Box::new(settings),
                    password,
                });
                cx.notify();
            }
            Err(error) => {
                tracing::info!(%error, "no login");
                let (field, said) = connect_trouble(error);
                self.complain(field, said, cx);
            }
        }
    }

    fn complain(&mut self, field: Option<Field>, text: Text, cx: &mut Context<Self>) {
        // What is wrong with the server has to be seen to be put right.
        let server = matches!(field, Some(Field::Host | Field::Port | Field::User))
            || matches!(text, strings::UNREACHABLE | strings::NO_ENCRYPTION);
        if server {
            self.server_open = Some(true);
        }
        self.trouble = Some((field, text));
        cx.notify();
    }
}
