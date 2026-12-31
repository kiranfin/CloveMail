//! Closing the app while a mail has not gone out yet: it is sent first or kept as a draft,
//! and nothing is cut off without a word.

use clove_core::compose::{DraftId, Event, State};
use clove_store::LeavingMail;
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, Window, div,
};

use super::Shell;
use crate::{
    components::{ActionButton, ButtonKind, Dialog, said},
    strings,
};

/// Where a quit stands that could not happen at once.
pub(super) enum Quit {
    /// Mails wait, and the user is asked what to do with them.
    Asking,
    /// These are being sent, and the window closes after them.
    Sending(Vec<DraftId>),
}

fn waits(mail: &LeavingMail) -> bool {
    matches!(mail.state, State::Waiting { .. })
}

fn under_way(mail: &LeavingMail) -> bool {
    matches!(mail.state, State::Sending { .. })
}

impl Shell {
    /// Whether the window may close at once. Otherwise the user is asked.
    pub(super) fn may_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.save_drafts(cx);
        if self.quit.is_some() {
            return false;
        }
        self.look_at_outbox(window, cx);
        let quit = if self.outbox.pending().any(waits) {
            Quit::Asking
        } else if self.outbox.pending().any(under_way) {
            Quit::Sending(self.ids(under_way))
        } else {
            return true;
        };
        self.ask_quit(quit, window, cx);
        false
    }

    /// "Quit" of the menu.
    pub(super) fn quit_from_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.may_quit(window, cx) {
            cx.quit();
        }
    }

    /// Closes for Setup, after asking if a mail would be cut off.
    pub(super) fn close_for_setup(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.may_quit(window, cx) {
            self.close_window(window, cx);
        }
    }

    fn ids(&self, which: fn(&LeavingMail) -> bool) -> Vec<DraftId> {
        let mails = self.outbox.pending().filter(|mail| which(mail));
        mails.map(|mail| mail.id).collect()
    }

    fn ask_quit(&mut self, quit: Quit, window: &mut Window, cx: &mut Context<Self>) {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        self.quit = Some((quit, focus));
        cx.notify();
    }

    fn stay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quit = None;
        self.give_up_setup(cx);
        self.give_back(window, cx);
        cx.notify();
    }

    fn close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.quit = None;
        self.save_drafts(cx);
        self.remember_window(window, cx);
        self.hand_over_setup(cx);
        window.remove_window();
    }

    fn send_and_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let waiting = self.ids(waits);
        for id in &waiting {
            self.move_mail(*id, Event::SendNow, cx);
        }
        self.book.servers().send();
        let mut all = self.ids(under_way);
        all.extend(waiting);
        self.ask_quit(Quit::Sending(all), window, cx);
        self.look_at_outbox(window, cx);
    }

    fn keep_and_quit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for id in self.ids(waits) {
            self.move_mail(id, Event::Edit, cx);
        }
        self.quit = None;
        // One may have left just now; `may_quit` waits for it.
        if self.may_quit(window, cx) {
            self.close_window(window, cx);
        }
    }

    /// Closes once the awaited mails are out, or stays open if one of them did not make it.
    pub(super) fn go_on_quitting(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(awaited) = self.quitting_for() else {
            return;
        };
        let left = self
            .outbox
            .pending()
            .filter(|mail| awaited.contains(&mail.id));
        let moving: Vec<_> = left
            .map(|mail| {
                matches!(
                    mail.state,
                    State::Sending { .. } | State::Waiting { attempts: 0, .. }
                )
            })
            .collect();
        let broken = moving.contains(&false);
        let any = !moving.is_empty();
        if broken {
            self.stay(window, cx);
            self.go_to(super::Page::Outbox);
        } else if !any && self.outbox.mails.is_some() {
            self.close_window(window, cx);
        }
    }

    pub(super) fn quit_question(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (quit, focus) = self.quit.as_ref()?;
        let shell = cx.entity().downgrade();
        let cancel = move |window: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the shell is gone.
            let _ = shell.update(cx, |this, cx| this.stay(window, cx));
        };
        let dialog = match quit {
            Quit::Asking => {
                let send = ActionButton::new("quit-send", strings::SEND_NOW, ButtonKind::Primary)
                    .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                        this.send_and_quit(window, cx);
                    }));
                let keep =
                    ActionButton::new("quit-keep", strings::KEEP_AS_DRAFT, ButtonKind::Secondary)
                        .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                            this.keep_and_quit(window, cx);
                        }));
                Dialog::new(strings::QUIT_TITLE, focus, cancel)
                    .child(said(strings::QUIT_DETAIL.get()))
                    .buttons([send, keep])
            }
            Quit::Sending(_) => {
                let quit =
                    ActionButton::new("quit-anyway", strings::QUIT_ANYWAY, ButtonKind::Danger)
                        .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                            this.close_window(window, cx);
                        }));
                let stay =
                    ActionButton::new("quit-stay", strings::STAY_OPEN, ButtonKind::Secondary)
                        .on_click(cx.listener(|this: &mut Self, _, window, cx| {
                            this.stay(window, cx);
                        }));
                Dialog::new(strings::QUIT_SENDING_TITLE, focus, cancel)
                    .child(said(strings::QUIT_SENDING_DETAIL.get()))
                    .buttons([quit, stay])
            }
        };
        Some(div().absolute().inset_0().child(dialog).into_any_element())
    }
}
