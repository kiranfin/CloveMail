//! Taking over a draft that only the server has: fetched, turned into one of ours and opened.
//! If it has looks that would be lost, the user is asked first.

use clove_core::compose::Draft;
use clove_store::{ListedDraft, MailStore, Result};
use clove_sync::{ForeignDraft, read_draft};
use gpui_kit::{
    AnyElement, Context, FocusHandle, IntoElement as _, ParentElement as _, Styled as _, Window,
    div,
};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, said},
    strings,
    views::reader::reason,
};

/// The draft that waits for the answer, and where the keyboard of the question is.
pub(super) struct Taking {
    listed: ListedDraft,
    found: ForeignDraft,
    pub(super) focus: FocusHandle,
}

impl Shell {
    /// Fetches the draft and opens it.
    pub(crate) fn open_server_draft(
        &mut self,
        listed: ListedDraft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy() || self.writing.fetching {
            return;
        }
        self.writing.fetching = true;
        let fetched = self.book.servers().whole(listed.account, listed.key);
        cx.spawn_in(window, async move |shell, cx| {
            let fetched = fetched.await;
            // The window is closing if the shell is gone.
            let _ = shell.update_in(cx, |this, window, cx| {
                this.writing.fetching = false;
                match fetched {
                    Ok(Ok(raw)) if !this.busy() && this.drafts.read(cx).lists(&listed) => {
                        this.look_at(listed, &raw, window, cx);
                    }
                    Ok(Ok(_)) => {}
                    Ok(Err(error)) => this.tell(reason(error), cx),
                    // A dropped answer means the sync thread is gone.
                    Err(_) => this.tell(strings::MAIL_OFFLINE, cx),
                }
            });
        })
        .detach();
    }

    fn look_at(
        &mut self,
        listed: ListedDraft,
        raw: &[u8],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(found) = read_draft(raw) else {
            self.tell(strings::MAIL_UNREADABLE, cx);
            return;
        };
        if !found.loses_formatting {
            self.take_over(&listed, found, window, cx);
            return;
        }
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.writing.taking = Some(Taking {
            listed,
            found,
            focus,
        });
        cx.notify();
    }

    /// Saves it as a draft of ours that the server's copy belongs to.
    fn save_as_ours(&self, listed: &ListedDraft, found: ForeignDraft) -> Result<Option<Draft>> {
        let identities = self.book.identities();
        let mut own = identities
            .iter()
            .filter(|one| one.account == listed.account);
        let Some(first) = own.clone().next() else {
            return Ok(None);
        };
        let written = own.find(|one| one.address.eq_ignore_ascii_case(&found.from));
        let mut draft = Draft::new(listed.account, written.unwrap_or(first).address.clone());
        (draft.to, draft.cc, draft.bcc) = (found.to, found.cc, found.bcc);
        draft.subject = found.subject;
        draft.text = found.text;
        draft.thread = found.thread;
        let files = found.files.into_iter();
        let files = files.map(|file| (file.name, Some(file.media_type), file.data));
        draft.files = self.keep(files.collect())?;
        Ok(Some(draft))
    }

    fn take_over(
        &mut self,
        listed: &ListedDraft,
        found: ForeignDraft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let saved = self.save_as_ours(listed, found).and_then(|draft| {
            let Some(draft) = draft else {
                return Ok(None);
            };
            let mut store = MailStore::open(&self.database)?;
            let now = jiff::Timestamp::now().as_second();
            let Some(id) = store.save_draft(None, &draft, now)? else {
                return Ok(None);
            };
            store.keep_server_draft(id, listed.account, listed.copy)?;
            Ok(Some((id, draft)))
        });
        match saved {
            Ok(Some((id, draft))) => {
                self.open_tab(Some(id), draft, true, window, cx);
                self.reload_drafts(cx);
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, "a draft of the server was not taken over");
                self.tell(strings::MAIL_UNREADABLE, cx);
            }
        }
    }

    pub(super) fn take_over_question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let focus = &self.writing.taking.as_ref()?.focus;
        let shell = cx.entity().downgrade();
        let cancel = move |window: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| this.answer_taking(false, window, cx));
        };
        let yes = ActionButton::new("as-text-yes", strings::AS_TEXT, ButtonKind::Primary).on_click(
            cx.listener(|this: &mut Self, _, window, cx| {
                this.answer_taking(true, window, cx);
            }),
        );
        let no = ActionButton::new("as-text-no", strings::CANCEL_OPEN, ButtonKind::Secondary)
            .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                this.answer_taking(false, window, cx);
            }));
        let dialog = Dialog::new(strings::AS_TEXT_TITLE, focus, cancel)
            .child(said(strings::AS_TEXT_DETAIL.get()))
            .buttons([yes, no]);
        Some(div().absolute().inset_0().child(dialog).into_any_element())
    }

    fn answer_taking(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(taking) = self.writing.taking.take() else {
            return;
        };
        self.focus.focus(window, cx);
        if open {
            self.take_over(&taking.listed, taking.found, window, cx);
        }
        cx.notify();
    }
}
