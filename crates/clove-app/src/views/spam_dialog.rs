//! What the spam filter knows and may do: what it has learned, which addresses have sure
//! spam moved, learning from the mails already there, and forgetting it all.

use std::path::PathBuf;

use clove_core::{
    mail::{Account, AccountId},
    spam::{NEEDED, Tally},
};
use clove_store::MailStore;
use gpui_kit::{
    AnyElement, AppContext as _, Context, EventEmitter, FocusHandle, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, Window, base::TestSupportExt as _, div,
    px,
};

use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Dialog, said},
    strings, theme,
};

/// The dialog was closed. `changed` if marks or mails may look different now.
pub(crate) struct SpamDone {
    pub(crate) changed: bool,
}

impl EventEmitter<SpamDone> for SpamDialog {}

/// What the database says.
struct Known {
    learned: Tally,
    /// Whether each address has sure spam moved, in the order of the addresses.
    moves: Vec<bool>,
}

/// Learning from the mails that are there.
#[derive(Clone, Copy)]
enum Learning {
    NotAsked,
    Running,
    Done(Tally),
}

pub(crate) struct SpamDialog {
    database: PathBuf,
    accounts: Vec<Account>,
    /// `None` if it cannot be read.
    known: Option<Known>,
    learning: Learning,
    /// The question before everything is forgotten is asked.
    forgetting: bool,
    /// The last change could not be saved.
    failed: bool,
    changed: bool,
    focus: FocusHandle,
}

fn read(database: &std::path::Path, accounts: &[Account]) -> clove_store::Result<Known> {
    let store = MailStore::open(database)?;
    let moves = accounts.iter().map(|account| store.moves_spam(account.id));
    Ok(Known {
        learned: store.learned()?,
        moves: moves.collect::<clove_store::Result<_>>()?,
    })
}

impl SpamDialog {
    pub(crate) fn new(
        database: PathBuf,
        accounts: Vec<Account>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let mut this = Self {
            database,
            accounts,
            known: None,
            learning: Learning::NotAsked,
            forgetting: false,
            failed: false,
            changed: false,
            focus,
        };
        this.look();
        this
    }

    fn look(&mut self) {
        let known = read(&self.database, &self.accounts);
        self.known = known
            .inspect_err(|error| tracing::warn!(%error, "the spam filter cannot be read"))
            .ok();
    }

    /// Writes with `change`, and reads anew.
    fn write(
        &mut self,
        change: impl FnOnce(&mut MailStore) -> clove_store::Result<()>,
        cx: &mut Context<Self>,
    ) {
        let written = MailStore::open(&self.database).and_then(|mut store| change(&mut store));
        if let Err(error) = &written {
            tracing::warn!(%error, "the spam filter cannot be saved");
        }
        self.failed = written.is_err();
        self.changed = true;
        self.look();
        cx.notify();
    }

    fn toggle_moving(&mut self, account: AccountId, moves: bool, cx: &mut Context<Self>) {
        self.write(|store| store.set_moves_spam(account, moves), cx);
    }

    /// The first click asks, the second one does it.
    fn forget(&mut self, cx: &mut Context<Self>) {
        if !self.forgetting {
            self.forgetting = true;
            cx.notify();
            return;
        }
        self.forgetting = false;
        self.learning = Learning::NotAsked;
        self.write(|store| store.forget_learned(None), cx);
    }

    /// Reading thousands of mails takes a while, so it runs away from the window thread.
    fn learn(&mut self, cx: &mut Context<Self>) {
        self.learning = Learning::Running;
        self.forgetting = false;
        let database = self.database.clone();
        cx.spawn(async move |dialog, cx| {
            let learned = cx
                .background_spawn(async move {
                    MailStore::open(&database).and_then(|mut store| store.learn_existing())
                })
                .await;
            // The dialog may be closed meanwhile; what was learned stays.
            let _ = dialog.update(cx, |this, cx| {
                this.failed = learned.is_err();
                this.learning = match learned {
                    Ok(learned) => Learning::Done(learned),
                    Err(error) => {
                        tracing::warn!(%error, "learning from the mails failed");
                        Learning::NotAsked
                    }
                };
                this.changed = true;
                this.look();
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        cx.emit(SpamDone {
            changed: self.changed,
        });
    }
}

fn numbers(before: strings::Text, tally: Tally) -> String {
    format!(
        "{before} {} {}, {} {}",
        tally.spam,
        strings::LEARNED_SPAM,
        tally.good,
        strings::LEARNED_GOOD
    )
}

/// A quiet paragraph.
fn note(text: impl Into<gpui_kit::SharedString>, cx: &Context<SpamDialog>) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    said(text)
        .text_size(px(12.))
        .text_color(muted)
        .into_any_element()
}

impl SpamDialog {
    /// What was learned, and whether that is enough.
    fn state(known: &Known, cx: &Context<Self>) -> AnyElement {
        let learned = known.learned;
        let ready = learned.spam >= NEEDED && learned.good >= NEEDED;
        let count = if learned == Tally::default() {
            strings::NOTHING_LEARNED.get().to_owned()
        } else {
            numbers(strings::LEARNED, learned)
        };
        let enough = if ready {
            strings::READY
        } else {
            strings::TOO_LITTLE
        };
        div()
            .id("spam-learned")
            .test_support()
            .child(said(count))
            .child(note(enough.get(), cx))
            .into_any_element()
    }

    /// A switch for each address. It can be switched on once the filter has learned enough.
    fn switches(&self, known: &Known, cx: &mut Context<Self>) -> AnyElement {
        let learned = known.learned;
        let ready = learned.spam >= NEEDED && learned.good >= NEEDED;
        let rows = self.accounts.iter().zip(&known.moves);
        let rows = rows.map(|(account, &moves)| {
            let id = account.id;
            let number = u64::try_from(id.0).unwrap_or_default();
            let toggle = cx.listener(move |this: &mut Self, _, _, cx| {
                this.toggle_moving(id, !moves, cx);
            });
            let name = account.settings.name.clone();
            CheckRow::new(("spam-move", number), name, moves, toggle).enabled(ready || moves)
        });
        div()
            .flex()
            .flex_col()
            .child(said(strings::MOVE_SURE.get()))
            .children(rows)
            .child(note(strings::PROVIDER_LEARNS.get(), cx))
            .into_any_element()
    }

    fn learning(&self, cx: &mut Context<Self>) -> AnyElement {
        let block = div().id("spam-existing").test_support().flex().flex_col();
        let block = block.gap(px(6.));
        if matches!(self.learning, Learning::Running) {
            return block
                .child(note(strings::LEARNING.get(), cx))
                .into_any_element();
        }
        let ask = cx.listener(|this: &mut Self, _, _, cx| this.learn(cx));
        let label = strings::LEARN_EXISTING;
        let button = ActionButton::new("spam-learn", label, ButtonKind::Secondary)
            .small()
            .on_click(ask);
        let said = match self.learning {
            Learning::Done(tally) => numbers(strings::JUST_LEARNED, tally),
            _ => strings::LEARN_EXISTING_DETAIL.get().to_owned(),
        };
        block
            .child(div().flex().child(button))
            .child(note(said, cx))
            .into_any_element()
    }
}

impl Render for SpamDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dialog = cx.entity().downgrade();
        let close = move |_: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the dialog is gone.
            let _ = dialog.update(cx, Self::close);
        };
        let done = cx.listener(|this: &mut Self, _, _, cx| this.close(cx));
        let done =
            ActionButton::new("spam-close", strings::CLOSE, ButtonKind::Secondary).on_click(done);
        let mut card = Dialog::new(strings::SPAM_FILTER, &self.focus, close)
            .child(note(strings::SPAM_LOCAL.get(), cx));
        let mut buttons = Vec::new();
        if let Some(known) = &self.known {
            card = card
                .child(Self::state(known, cx))
                .child(self.switches(known, cx))
                .child(self.learning(cx));
            let label = if self.forgetting {
                strings::FORGET_SURE
            } else {
                strings::FORGET
            };
            let forget = cx.listener(|this: &mut Self, _, _, cx| this.forget(cx));
            let empty = known.learned == Tally::default();
            let running = matches!(self.learning, Learning::Running);
            if !empty && !running {
                let kind = ButtonKind::SecondaryDanger;
                buttons.push(ActionButton::new("spam-forget", label, kind).on_click(forget));
            }
        }
        if self.failed || self.known.is_none() {
            let bad = theme::current(cx).colors.bad;
            card = card.child(
                div()
                    .id("spam-trouble")
                    .test_support()
                    .text_color(bad)
                    .child(said(strings::SPAM_FAILED.get())),
            );
        }
        buttons.push(done);
        card.buttons(buttons)
    }
}
