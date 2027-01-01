//! What happens on "save": the fields are checked, then the server is asked if anything
//! about the login is new.

use clove_core::mail::{AccountDraft, AccountSettings, DraftError, SendSettings, Server, SignIn};
use clove_sync::{ConnectError, Proof, SecretString};
use gpui_kit::{AppContext as _, Context};

use super::{
    AccountDialog, AccountEvent, Field,
    folders::Tab,
    microsoft::LoginStep,
    sender::known_server,
    text,
    trouble::{connect_trouble, draft_trouble, sending_trouble},
};
use crate::{
    accounts::NewSecret,
    strings::{self, Text},
};

/// What is to be saved, and what the servers are asked about before.
struct Question {
    settings: AccountSettings,
    send: SendSettings,
    ask: Option<Ask>,
}

/// What to try the servers with, and what of it is new and has to be saved.
struct Ask {
    proof: Proof,
    keep: Option<NewSecret>,
}

/// Whether the server or the login differs from what was saved.
fn login_changed(before: &AccountSettings, now: &AccountSettings) -> bool {
    !before.shares_login(now) || before.server != now.server || before.sign_in != now.sign_in
}

impl AccountDialog {
    /// The account as the fields describe it right now.
    pub(super) fn typed(&self, cx: &Context<Self>) -> Result<AccountSettings, DraftError> {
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
            sign_in: self.sign_in_kind(cx),
        };
        draft.settings(self.color, self.symbol)
    }

    /// Whether the server has to be asked before saving.
    pub(super) fn needs_check(&self, cx: &Context<Self>) -> bool {
        let Some((before, _)) = &self.editing else {
            return true;
        };
        let new_secret = match self.sign_in_kind(cx) {
            SignIn::Password => !text(&self.fields.password, cx).is_empty(),
            SignIn::Microsoft => matches!(self.microsoft.step, LoginStep::Done(_)),
        };
        new_secret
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
        if self.checking() || self.waiting_for_browser() || self.cannot_sign_in(cx) {
            return;
        }
        match self.prepare(cx) {
            Ok(Question {
                settings,
                send,
                ask: None,
            }) => cx.emit(AccountEvent::Save {
                settings: Box::new(settings),
                send: Box::new(send),
                secret: None,
                looks: self.folders.looks.clone(),
            }),
            Ok(Question {
                settings,
                send,
                ask: Some(ask),
            }) => self.ask_server(settings, send, ask, cx),
            Err(None) => self.start_login(cx),
            Err(Some((field, said))) => {
                self.trouble_place = None;
                self.complain(field, said, cx);
            }
        }
    }

    /// What is typed and what to ask the servers with. An error of `None` means that the
    /// browser has to be asked first.
    fn prepare(&self, cx: &Context<Self>) -> Result<Question, Option<(Option<Field>, Text)>> {
        let settings = self.typed(cx).map_err(draft_trouble)?;
        let twice = self
            .others
            .iter()
            .any(|other| other.address == settings.address || other.shares_login(&settings));
        if twice {
            return Err(Some((Some(Field::Address), strings::ALREADY_ADDED)));
        }
        let send = self.typed_sending(&settings, cx)?;
        if self.must_sign_in(cx) {
            return Err(None);
        }
        let ask = if self.needs_check(cx) {
            Some(self.ask_for(&settings, send.server.as_ref(), cx)?)
        } else {
            None
        };
        Ok(Question {
            settings,
            send,
            ask,
        })
    }

    fn ask_for(
        &self,
        settings: &AccountSettings,
        sending: Option<&Server>,
        cx: &Context<Self>,
    ) -> Result<Ask, (Option<Field>, Text)> {
        if settings.sign_in == SignIn::Password {
            let password = self.password_for(settings, sending, cx)?;
            // A password that was not typed is saved already.
            let typed = !text(&self.fields.password, cx).is_empty();
            let keep = typed.then(|| NewSecret::Password(password.clone()));
            let proof = Proof::Password(password);
            return Ok(Ask { proof, keep });
        }
        if let LoginStep::Done(tokens) = &self.microsoft.step {
            return Ok(Ask {
                proof: Proof::Token(tokens.access().clone()),
                keep: Some(NewSecret::Login(tokens.clone())),
            });
        }
        let gone = (None, strings::LOGIN_GONE);
        let (before, _) = self.editing.as_ref().ok_or(gone)?;
        let saved = self.servers.proof(&before.settings);
        let proof = saved.map_err(|_| (None, strings::VAULT_FAILED))?;
        Ok(Ask {
            proof: proof.ok_or(gone)?,
            keep: None,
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

    fn ask_server(
        &mut self,
        settings: AccountSettings,
        send: SendSettings,
        ask: Ask,
        cx: &mut Context<Self>,
    ) {
        let Ask { proof, keep } = ask;
        let servers = self.servers.clone();
        self.trouble = None;
        self.running = Some(cx.spawn(async move |this, cx| {
            let asked = settings.clone();
            let sending = send.server.clone();
            let answer = cx
                .background_spawn(async move {
                    servers.check(&asked, &proof).map_err(|e| (e, false))?;
                    if let Some(server) = sending {
                        let answer = match servers.check_sending(&asked, &server, &proof) {
                            // Such a Microsoft address sends through Graph instead, which
                            // the outbox switches to with its first mail.
                            Err(ConnectError::Rejected) if asked.sign_in == SignIn::Microsoft => {
                                Ok(())
                            }
                            other => other,
                        };
                        answer.map_err(|e| (e, true))?;
                    }
                    Ok(())
                })
                .await;
            // The dialog is gone if it was closed meanwhile; then nothing is to be done.
            let _ = this.update(cx, |this, cx| {
                this.answered(answer, settings, send, keep, cx);
            });
        }));
        cx.notify();
    }

    fn answered(
        &mut self,
        answer: Result<(), (ConnectError, bool)>,
        mut settings: AccountSettings,
        mut send: SendSettings,
        secret: Option<NewSecret>,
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
                    secret,
                    looks: self.folders.looks.clone(),
                });
                cx.notify();
            }
            Err((error, sending)) => {
                tracing::info!(%error, sending, "no login");
                let (field, said) = match (settings.sign_in, error) {
                    (SignIn::Microsoft, ConnectError::Rejected) => {
                        (None, strings::MICROSOFT_REJECTED)
                    }
                    _ if sending => sending_trouble(error),
                    _ => connect_trouble(error),
                };
                self.trouble_place = sending.then_some(strings::SENDING_FAILED);
                self.complain(field, said, cx);
            }
        }
    }

    pub(super) fn complain(&mut self, field: Option<Field>, text: Text, cx: &mut Context<Self>) {
        // What went wrong stands at the fields.
        self.folders.tab = Tab::Account;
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
