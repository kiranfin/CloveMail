//! What happens on "save": the fields are checked, then the server is asked if anything
//! about the login is new.

use clove_core::mail::{
    AccountDraft, AccountError, AccountSettings, DraftError, SendSettings, Server,
};
use clove_sync::{ConnectError, SecretString};
use gpui_kit::{AppContext as _, Context};

use super::{AccountDialog, AccountEvent, Field, sender::known_server, text};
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

/// The same for the server for sending, whose fields are others.
fn sending_trouble(error: ConnectError) -> (Option<Field>, Text) {
    match connect_trouble(error) {
        (Some(Field::Host), text) => (Some(Field::SmtpHost), text),
        (Some(Field::Port), text) => (Some(Field::SmtpPort), text),
        (field, _) if error == ConnectError::Rejected => (field, strings::SEND_REJECTED),
        other => other,
    }
}

/// What the servers are asked about.
struct Question {
    settings: AccountSettings,
    send: SendSettings,
    password: Option<SecretString>,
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
        let Some((before, _)) = &self.editing else {
            return true;
        };
        !text(&self.fields.password, cx).is_empty()
            || self.sending_changed(cx)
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
            Ok(Question {
                settings,
                send,
                password: None,
            }) => cx.emit(AccountEvent::Save {
                settings: Box::new(settings),
                send: Box::new(send),
                password: None,
            }),
            Ok(question) => self.ask_server(question, cx),
            Err((field, said)) => {
                self.trouble_place = None;
                self.complain(field, said, cx);
            }
        }
    }

    /// What is typed, and the password to ask the servers with if they have to be asked.
    fn prepare(&self, cx: &Context<Self>) -> Result<Question, (Option<Field>, Text)> {
        let settings = self.typed(cx).map_err(draft_trouble)?;
        let twice = self
            .others
            .iter()
            .any(|other| other.address == settings.address || other.shares_login(&settings));
        if twice {
            return Err((Some(Field::Address), strings::ALREADY_ADDED));
        }
        let send = self.typed_sending(&settings, cx)?;
        let password = if self.needs_check(cx) {
            Some(self.password_for(&settings, send.server.as_ref(), cx)?)
        } else {
            None
        };
        Ok(Question {
            settings,
            send,
            password,
        })
    }

    /// What was typed, or else the saved password, which never goes to another server or
    /// user than it was typed for.
    fn password_for(
        &self,
        settings: &AccountSettings,
        sending: Option<&Server>,
        cx: &Context<Self>,
    ) -> Result<SecretString, (Option<Field>, Text)> {
        let typed = text(&self.fields.password, cx);
        if !typed.is_empty() {
            return Ok(typed.into());
        }
        let missing = (Some(Field::Password), strings::NO_PASSWORD);
        let (before, send) = self.editing.as_ref().ok_or(missing)?;
        let known = known_server(before, send);
        let elsewhere = sending
            .is_some_and(|new| !known.is_some_and(|old| old.host.eq_ignore_ascii_case(&new.host)));
        if !before.settings.shares_login(settings) || elsewhere {
            return Err(missing);
        }
        let saved = self.servers.password(&before.settings);
        saved
            .map_err(|_| (None, strings::VAULT_FAILED))?
            .ok_or(missing)
    }

    fn ask_server(&mut self, question: Question, cx: &mut Context<Self>) {
        let Question {
            settings,
            send,
            password: Some(password),
        } = question
        else {
            return;
        };
        // A password that was not typed is saved already.
        let typed = !text(&self.fields.password, cx).is_empty();
        let servers = self.servers.clone();
        self.trouble = None;
        self.running = Some(cx.spawn(async move |this, cx| {
            let (asked, secret) = (settings.clone(), password.clone());
            let sending = send.server.clone();
            let answer = cx
                .background_spawn(async move {
                    servers.check(&asked, &secret).map_err(|e| (e, false))?;
                    if let Some(server) = sending {
                        let answer = servers.check_sending(&asked, &server, &secret);
                        answer.map_err(|e| (e, true))?;
                    }
                    Ok(())
                })
                .await;
            // The dialog is gone if it was closed meanwhile; then nothing is to be done.
            let _ = this.update(cx, |this, cx| {
                this.answered(answer, settings, send, typed.then_some(password), cx);
            });
        }));
        cx.notify();
    }

    fn answered(
        &mut self,
        answer: Result<(), (ConnectError, bool)>,
        mut settings: AccountSettings,
        mut send: SendSettings,
        password: Option<SecretString>,
        cx: &mut Context<Self>,
    ) {
        self.running = None;
        match answer {
            Ok(()) => {
                // What the servers do not care about may have changed while they were asked.
                settings.color = self.color;
                settings.symbol = self.symbol;
                if let Ok(now) = self.typed(cx) {
                    settings.name = now.name;
                }
                if let Ok(now) = self.typed_sending(&settings, cx) {
                    send = SendSettings {
                        server: send.server,
                        ..now
                    };
                }
                cx.emit(AccountEvent::Save {
                    settings: Box::new(settings),
                    send: Box::new(send),
                    password,
                });
                cx.notify();
            }
            Err((error, sending)) => {
                tracing::info!(%error, sending, "no login");
                let (field, said) = if sending {
                    sending_trouble(error)
                } else {
                    connect_trouble(error)
                };
                self.trouble_place = sending.then_some(strings::SENDING_FAILED);
                self.complain(field, said, cx);
            }
        }
    }

    fn complain(&mut self, field: Option<Field>, text: Text, cx: &mut Context<Self>) {
        // What is wrong with the server has to be seen to be put right.
        let server = matches!(
            field,
            Some(Field::Host | Field::Port | Field::User | Field::SmtpHost | Field::SmtpPort)
        ) || matches!(text, strings::UNREACHABLE | strings::NO_ENCRYPTION);
        if server {
            self.server_open = Some(true);
        }
        if field == Some(Field::Alias) {
            self.show_sender();
        }
        self.trouble = Some((field, text));
        cx.notify();
    }
}
