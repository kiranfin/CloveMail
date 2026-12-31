//! Throwing a draft away, which is asked about first.

use clove_core::{compose::DraftId, mail::AccountId};
use clove_store::{MailStore, ServerDraft};
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};

use super::{super::composer::Composer, Shell};
use crate::{
    components::{ActionButton, ButtonKind, Dialog, said},
    strings,
};

/// What is asked about.
#[derive(Clone, Copy)]
pub(super) enum Question {
    /// Throw away the draft of the tab at this place.
    Tab(usize),
    /// Throw away this one from the list.
    Saved(DraftId),
    /// Throw away one that only the server has.
    Listed(AccountId, ServerDraft),
}

impl Shell {
    /// The toolbar's way to throw away the draft on screen. One with nothing to lose needs no
    /// question.
    pub(super) fn discard_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.writing.front else {
            return;
        };
        let composer = self.writing.tabs[front].composer.clone();
        if composer.update(cx, |composer, cx| composer.nothing_to_lose(cx)) {
            self.close_tab(front, window, cx);
        } else {
            self.ask(Question::Tab(front), window, cx);
        }
    }

    pub(crate) fn ask_discard(&mut self, id: DraftId, window: &mut Window, cx: &mut Context<Self>) {
        self.ask(Question::Saved(id), window, cx);
    }

    pub(super) fn ask_discard_listed(
        &mut self,
        account: AccountId,
        copy: ServerDraft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ask(Question::Listed(account, copy), window, cx);
    }

    fn discard_listed(
        &mut self,
        account: AccountId,
        copy: ServerDraft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let gone =
            MailStore::open(&self.database).and_then(|mut s| s.discard_listed(account, copy));
        match gone {
            Ok(()) => self.book.servers().tidy(),
            Err(error) => {
                tracing::warn!(%error, "a draft of the server was not discarded");
                self.tell(strings::DISCARD_FAILED, cx);
            }
        }
        self.reload_drafts(cx);
        self.give_back(window, cx);
    }

    fn ask(&mut self, question: Question, window: &mut Window, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.writing.asking = Some((question, focus));
        cx.notify();
    }

    fn answered(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.writing.asking = None;
        self.give_back(window, cx);
        cx.notify();
    }

    fn discard(&mut self, question: Question, window: &mut Window, cx: &mut Context<Self>) {
        self.writing.asking = None;
        let (id, tab) = match question {
            Question::Listed(account, copy) => {
                self.discard_listed(account, copy, window, cx);
                return;
            }
            Question::Tab(index) => {
                let composer = self.writing.tabs[index].composer.clone();
                composer.update(cx, Composer::save);
                (composer.read(cx).id(), Some(index))
            }
            Question::Saved(id) => {
                let tabs = &self.writing.tabs;
                let open = tabs
                    .iter()
                    .position(|t| t.composer.read(cx).id() == Some(id));
                (Some(id), open)
            }
        };
        if let Some(id) = id {
            let gone = MailStore::open(&self.database).and_then(|mut s| s.discard_draft(id));
            match gone {
                Ok(true) => self.book.servers().tidy(),
                // On its way out, or the database failed: the tab stays with it.
                other => {
                    if let Err(error) = other {
                        tracing::warn!(%error, "a draft was not discarded");
                    }
                    self.tell(strings::DISCARD_FAILED, cx);
                    self.answered(window, cx);
                    return;
                }
            }
        }
        match tab {
            Some(index) => self.remove_tab(index, window, cx),
            None => self.give_back(window, cx),
        }
        self.reload_drafts(cx);
    }

    pub(super) fn discard_question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (question, focus) = self.writing.asking.as_ref()?;
        let question = *question;
        let shell = cx.entity().downgrade();
        let cancel = move |window: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| this.answered(window, cx));
        };
        let yes = ActionButton::new("discard-yes", strings::DISCARD, ButtonKind::Danger).on_click(
            cx.listener(move |this: &mut Self, _, window, cx| this.discard(question, window, cx)),
        );
        let no = ActionButton::new("discard-no", strings::KEEP, ButtonKind::Secondary)
            .on_click(cx.listener(|this: &mut Self, _, window, cx| this.answered(window, cx)));
        let dialog = Dialog::new(strings::DISCARD_TITLE, focus, cancel)
            .child(said(strings::DISCARD_DETAIL.get()))
            .buttons([yes, no]);
        Some(div().absolute().inset_0().child(dialog).into_any_element())
    }
}
