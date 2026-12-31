//! "Send": what is checked and asked first, and how a mail gets into the outbox.

use std::time::SystemTime;

use clove_core::{
    compose::{Draft, DraftId, Question, all_usable, questions},
    mail::sending_server,
};
use clove_store::MailStore;
use clove_sync::{Outgoing, OutgoingFile, build_mail, new_message_id};
use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, IntoElement as _, ParentElement as _, Styled as _,
    Window, div,
};

use super::{super::composer::Composer, Shell};
use crate::{
    components::{ActionButton, ButtonKind, Dialog, said},
    strings,
};

/// The question before a mail goes out, and where its keyboard is.
pub(super) struct SendAnyway {
    composer: Entity<Composer>,
    about: Vec<Question>,
    pub(super) focus: FocusHandle,
}

impl Shell {
    /// Sends the mail on screen, after at most one question.
    pub(super) fn send_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() || self.covered() {
            return;
        }
        let Some(composer) = self.writing.composer().cloned() else {
            return;
        };
        let draft = composer.update(cx, |composer, cx| composer.gather(cx));
        if let Some(why) = self.in_the_way(&draft) {
            self.tell(why, cx);
            return;
        }
        let about = questions(&draft.subject, &draft.text, draft.files.len());
        if about.is_empty() {
            self.dispatch(&composer, window, cx);
            return;
        }
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.sending = Some(SendAnyway {
            composer,
            about,
            focus,
        });
        cx.notify();
    }

    /// Why this mail cannot go out as it is.
    fn in_the_way(&self, draft: &Draft) -> Option<strings::Text> {
        let lists = [&draft.to, &draft.cc, &draft.bcc];
        if lists.iter().all(|list| list.is_empty()) {
            return Some(strings::NEEDS_RECIPIENT);
        }
        if !lists.iter().all(|list| all_usable(list)) {
            return Some(strings::BAD_RECIPIENT);
        }
        let account = self
            .book
            .accounts()
            .iter()
            .find(|a| a.id == draft.account)?;
        let saved =
            MailStore::open(&self.database).and_then(|store| store.sending_server(draft.account));
        let known = match saved {
            Ok(saved) => saved.or_else(|| sending_server(&account.settings.address)),
            Err(error) => {
                tracing::warn!(%error, "the server for sending is not known");
                return Some(strings::NOT_PREPARED);
            }
        };
        known.is_none().then_some(strings::NO_SENDING_SERVER)
    }

    /// Puts the mail into the outbox and closes its tab.
    fn dispatch(
        &mut self,
        composer: &Entity<Composer>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let saved = composer.update(cx, Composer::save_to_send);
        if !saved.is_some_and(|(id, draft)| self.queue(id, &draft, cx)) {
            self.tell(strings::NOT_PREPARED, cx);
            return;
        }
        let tabs = &self.writing.tabs;
        if let Some(index) = tabs.iter().position(|tab| tab.composer == *composer) {
            let account = composer.read(cx).account();
            self.remember_sender(account, cx);
            self.remove_tab(index, window, cx);
        }
        self.book.servers().send();
        self.reload_drafts(cx);
        self.look_at_outbox(window, cx);
    }

    /// Builds the mail and writes it down as waiting. `false` if that failed.
    fn queue(&self, id: DraftId, draft: &Draft, cx: &Context<Self>) -> bool {
        let sender_name = self.book.sending(draft.account).sender_name;
        let due = self.outbox.clock.now(cx) + self.settings.undo.seconds();
        let queued = MailStore::open(&self.database).and_then(|mut store| {
            let files = draft.files.iter().map(|file| {
                Ok(OutgoingFile {
                    name: file.name.clone(),
                    media_type: file.media_type.clone(),
                    data: store.file_content(file)?,
                })
            });
            let files = files.collect::<clove_store::Result<Vec<_>>>()?;
            let built = new_message_id(&draft.from).and_then(|message_id| {
                let built = build_mail(&Outgoing {
                    draft,
                    sender_name: &sender_name,
                    files: &files,
                    message_id: &message_id,
                    date: SystemTime::now(),
                })?;
                Ok((message_id, built))
            });
            match built {
                Ok((message_id, built)) => store.queue(id, &message_id, &built.wire, due),
                Err(error) => {
                    tracing::warn!(%error, "a mail was not built");
                    Ok(false)
                }
            }
        });
        queued
            .inspect_err(|error| tracing::warn!(%error, "a mail was not queued"))
            .unwrap_or(false)
    }

    fn answer_sending(&mut self, send: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(asked) = self.sending.take() else {
            return;
        };
        if let Some(front) = self.writing.front {
            self.show_tab(front, window, cx);
        }
        if send {
            self.dispatch(&asked.composer, window, cx);
        }
        cx.notify();
    }

    pub(super) fn send_question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let asked = self.sending.as_ref()?;
        let shell = cx.entity().downgrade();
        let cancel = move |window: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| this.answer_sending(false, window, cx));
        };
        let yes = ActionButton::new("send-yes", strings::SEND, ButtonKind::Primary).on_click(
            cx.listener(|this: &mut Self, _, window, cx| this.answer_sending(true, window, cx)),
        );
        let no = ActionButton::new("send-no", strings::BACK, ButtonKind::Secondary).on_click(
            cx.listener(|this: &mut Self, _, window, cx| this.answer_sending(false, window, cx)),
        );
        let dialog = asked.about.iter().fold(
            Dialog::new(strings::SEND_ANYWAY_TITLE, &asked.focus, cancel),
            |dialog, question| {
                let reason = match question {
                    Question::NoSubject => strings::ASK_NO_SUBJECT,
                    Question::MissingAttachment => strings::ASK_NO_FILE,
                };
                dialog.child(said(reason.get()))
            },
        );
        let dialog = dialog.buttons([yes, no]);
        Some(div().absolute().inset_0().child(dialog).into_any_element())
    }
}
