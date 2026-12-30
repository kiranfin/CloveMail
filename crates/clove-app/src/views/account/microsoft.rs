//! The Microsoft login in the dialog: when it takes the place of the password, waiting for
//! the browser, and what is said about it.

use clove_core::mail::{Preset, Provider, SignIn, clean_name};
use clove_sync::{LoginError, Tokens};
use gpui_kit::{
    AnyElement, ClipboardItem, Context, IntoElement as _, ParentElement as _, Styled as _, Task,
    div,
};

use super::AccountDialog;
use crate::{
    components::{ActionButton, ButtonKind, MessageKind, message, said},
    strings::{self, Text},
};

/// What the dialog knows about the Microsoft login.
#[derive(Default)]
pub(super) struct Microsoft {
    /// The user picked it for an address that does not say by itself.
    pub(super) chosen: bool,
    /// The saved address sends through Microsoft Graph, which needs a permission of its own.
    pub(super) by_graph: bool,
    pub(super) step: LoginStep,
}

/// Where the login stands.
#[derive(Default)]
pub(super) enum LoginStep {
    #[default]
    None,
    /// The browser is open. Dropping the task gives the login up.
    Waiting { url: String, _task: Task<()> },
    /// Done, and not saved yet.
    Done(Tokens),
}

/// Where Microsoft says how IMAP is switched on.
const IMAP_PAGE: &str = "https://support.microsoft.com/office/8361e398-8af4-4e97-b147-6c6c4ac95353";

/// Why the browser came back without a login, in words.
fn login_text(error: LoginError) -> Text {
    match error {
        LoginError::Denied => strings::LOGIN_DENIED,
        LoginError::TimedOut => strings::LOGIN_TIMED_OUT,
        LoginError::Offline => strings::LOGIN_OFFLINE,
        LoginError::Port | LoginError::Refused => strings::LOGIN_FAILED,
    }
}

impl AccountDialog {
    /// Whether this address logs in at Microsoft instead of with a password.
    pub(super) fn uses_microsoft(&self, cx: &Context<Self>) -> bool {
        self.microsoft.chosen || self.preset(cx) == Some(Preset::NeedsMicrosoftLogin)
    }

    pub(super) fn sign_in_kind(&self, cx: &Context<Self>) -> SignIn {
        if self.uses_microsoft(cx) {
            SignIn::Microsoft
        } else {
            SignIn::Password
        }
    }

    /// Microsoft is needed, and this build has no way there.
    pub(super) fn cannot_sign_in(&self, cx: &Context<Self>) -> bool {
        self.uses_microsoft(cx) && !self.servers.offers_microsoft()
    }

    pub(super) fn waiting_for_browser(&self) -> bool {
        matches!(self.microsoft.step, LoginStep::Waiting { .. })
    }

    /// The saved account logs in at Microsoft already, with the same mailbox.
    fn keeps_login(&self, cx: &Context<Self>) -> bool {
        let Some((before, _)) = &self.editing else {
            return false;
        };
        before.settings.sign_in == SignIn::Microsoft
            && self
                .typed(cx)
                .is_ok_and(|now| before.settings.shares_login(&now))
    }

    /// The browser has to be asked before anything can be checked.
    pub(super) fn must_sign_in(&self, cx: &Context<Self>) -> bool {
        self.uses_microsoft(cx)
            && !matches!(self.microsoft.step, LoginStep::Done(_))
            && !self.keeps_login(cx)
    }

    /// An address of another domain may belong to Microsoft too, as at many universities.
    pub(super) fn offers_switch(&self, cx: &Context<Self>) -> bool {
        let other = matches!(
            self.preset(cx),
            Some(Preset::Password {
                provider: Provider::Other,
                ..
            })
        );
        other && !self.microsoft.chosen && self.servers.offers_microsoft()
    }

    /// The address stays the Graph one as long as it keeps its login.
    fn sends_by_graph(&self, cx: &Context<Self>) -> bool {
        self.microsoft.by_graph && self.keeps_login(cx)
    }

    /// Opens the browser and waits for it.
    pub(in crate::views) fn start_login(&mut self, cx: &mut Context<Self>) {
        let address = super::text(&self.fields.address, cx);
        let page = gpui_kit::SharedString::from(strings::LOGIN_PAGE);
        let pending = match self
            .servers
            .sign_in(address.trim(), &page, self.microsoft.by_graph)
        {
            Ok(pending) => pending,
            Err(error) => return self.complain(None, login_text(error), cx),
        };
        let url = pending.url().to_owned();
        cx.open_url(&url);
        self.trouble = None;
        let task = cx.spawn(async move |this, cx| {
            let outcome = pending.finish().await;
            // The dialog is gone if it was closed meanwhile; then nothing is to be done.
            let _ = this.update(cx, |this, cx| this.signed_in(outcome, cx));
        });
        self.microsoft.step = LoginStep::Waiting { url, _task: task };
        cx.notify();
    }

    fn signed_in(&mut self, outcome: Result<Tokens, LoginError>, cx: &mut Context<Self>) {
        match outcome {
            Ok(tokens) => {
                self.microsoft.step = LoginStep::Done(tokens);
                self.submit(cx);
            }
            Err(error) => {
                tracing::info!(%error, "no Microsoft login");
                self.microsoft.step = LoginStep::None;
                self.complain(None, login_text(error), cx);
            }
        }
        cx.notify();
    }

    /// The link to a login in the browser, or to another one for a saved account.
    pub(super) fn login_link(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let this = cx.entity().downgrade();
        let switch = self.offers_switch(cx);
        let (id, label) = if switch {
            ("account-microsoft", strings::USE_MICROSOFT)
        } else if self.can_sign_in_again(cx) && self.sends_by_graph(cx) {
            ("account-sign-in-again", strings::ALLOW_SENDING)
        } else if self.can_sign_in_again(cx) {
            ("account-sign-in-again", strings::SIGN_IN_AGAIN)
        } else {
            return None;
        };
        let button =
            ActionButton::new(id, label, ButtonKind::Secondary).on_click(move |_, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    if switch {
                        this.microsoft.chosen = true;
                        this.trouble = None;
                        this.running = None;
                        cx.notify();
                    } else {
                        this.start_login(cx);
                    }
                });
            });
        Some(
            div()
                .flex()
                .flex_shrink_0()
                .child(button)
                .into_any_element(),
        )
    }

    /// A saved login, or one the mailbox did not take, can be replaced.
    fn can_sign_in_again(&self, cx: &Context<Self>) -> bool {
        let refused = matches!(self.microsoft.step, LoginStep::Done(_)) && self.trouble.is_some();
        !self.waiting_for_browser() && (refused || self.keeps_login(cx))
    }

    /// What helps with the trouble on screen, below what it says.
    pub(super) fn trouble_help(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let Some((_, trouble)) = self.trouble else {
            return Vec::new();
        };
        if trouble == strings::LOGIN_DENIED {
            let text = strings::ADMIN_REQUEST.to_string();
            let copy = ActionButton::new(
                "account-copy-request",
                strings::COPY_REQUEST,
                ButtonKind::Secondary,
            )
            .on_click(move |_, _, cx| {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            });
            return vec![div().flex().child(copy).into_any_element()];
        }
        if trouble != strings::MICROSOFT_REJECTED {
            return Vec::new();
        }
        let guide = ActionButton::new(
            "account-imap-page",
            strings::IMAP_PAGE,
            ButtonKind::Secondary,
        )
        .on_click(|_, _, cx| cx.open_url(IMAP_PAGE));
        let guide = div().flex().child(guide).into_any_element();
        let other = self
            .other_account(cx)
            .map(|line| said(line).into_any_element());
        other.into_iter().chain([guide]).collect()
    }

    /// Both addresses, if somebody else signed in than was typed.
    fn other_account(&self, cx: &Context<Self>) -> Option<String> {
        let LoginStep::Done(tokens) = &self.microsoft.step else {
            return None;
        };
        let used = clean_name(tokens.account()?);
        let typed = super::text(&self.fields.address, cx);
        let typed = typed.trim();
        (!used.eq_ignore_ascii_case(typed)).then(|| {
            let (signed_in, pick) = (strings::SIGNED_IN_AS, strings::PICK_INSTEAD);
            format!("{signed_in} {used}. {pick} {typed}.")
        })
    }

    /// What happens with a Microsoft address, above the buttons of the dialog.
    pub(super) fn microsoft_help(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.cannot_sign_in(cx) {
            let detail = vec![said(strings::MICROSOFT_DETAIL).into_any_element()];
            return message(MessageKind::Warning, strings::MICROSOFT_HELP, detail, cx)
                .into_any_element();
        }
        if let LoginStep::Waiting { url, .. } = &self.microsoft.step {
            let url = url.clone();
            let again = ActionButton::new(
                "account-browser-again",
                strings::OPEN_BROWSER_AGAIN,
                ButtonKind::Secondary,
            )
            .on_click(move |_, _, cx| cx.open_url(&url));
            let detail = vec![
                said(strings::WAITING_DETAIL).into_any_element(),
                div().flex().child(again).into_any_element(),
            ];
            return message(MessageKind::Question, strings::WAITING_HELP, detail, cx)
                .into_any_element();
        }
        let (heading, detail) = if self.sends_by_graph(cx) {
            (strings::GRAPH_HELP, strings::GRAPH_DETAIL)
        } else {
            (strings::LOGIN_HELP, strings::LOGIN_DETAIL)
        };
        let detail = vec![said(detail).into_any_element()];
        message(MessageKind::Question, heading, detail, cx).into_any_element()
    }
}
