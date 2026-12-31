//! What the spam filter knows and may do: what it has learned, which addresses have sure
//! spam moved, learning from the mails already there, and forgetting it all.

use std::path::PathBuf;

use clove_core::{
    mail::{Account, AccountId},
    spam::{NEEDED, Tally},
};
use clove_store::MailStore;
use gpui_kit::{
    AnyElement, AppContext as _, Context, EventEmitter, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Styled as _, Window, base::TestSupportExt as _, div,
    px,
};

use crate::{
    components::{ActionButton, ButtonKind, CheckRow, said},
    strings, theme,
};

/// Marks or mails may look different now.
pub(super) struct SpamChanged;

impl EventEmitter<SpamChanged> for SpamSettings {}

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

pub(super) struct SpamSettings {
    database: PathBuf,
    accounts: Vec<Account>,
    /// `None` if it cannot be read.
    known: Option<Known>,
    learning: Learning,
    /// The question before everything is forgotten is asked.
    forgetting: bool,
    /// The last change could not be saved.
    failed: bool,
}

fn read(database: &std::path::Path, accounts: &[Account]) -> clove_store::Result<Known> {
    let store = MailStore::open(database)?;
    let moves = accounts.iter().map(|account| store.moves_spam(account.id));
    Ok(Known {
        learned: store.learned()?,
        moves: moves.collect::<clove_store::Result<_>>()?,
    })
}

impl SpamSettings {
    /// Reads nothing yet: the database is only asked once the section is shown.
    pub(super) fn new(database: PathBuf, accounts: Vec<Account>) -> Self {
        Self {
            database,
            accounts,
            known: None,
            learning: Learning::NotAsked,
            forgetting: false,
            failed: false,
        }
    }

    /// Takes over the addresses as they are now.
    pub(super) fn follow(&mut self, accounts: Vec<Account>, cx: &mut Context<Self>) {
        self.accounts = accounts;
        self.look_again(cx);
    }

    /// Reads anew, and forgets a question that was asked before the section was left.
    pub(super) fn look_again(&mut self, cx: &mut Context<Self>) {
        self.forgetting = false;
        self.failed = false;
        self.look();
        cx.notify();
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
        self.look();
        cx.emit(SpamChanged);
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
            // The page may be gone meanwhile; what was learned stays.
            let _ = dialog.update(cx, |this, cx| {
                this.failed = learned.is_err();
                this.learning = match learned {
                    Ok(learned) => Learning::Done(learned),
                    Err(error) => {
                        tracing::warn!(%error, "learning from the mails failed");
                        Learning::NotAsked
                    }
                };
                this.look();
                cx.emit(SpamChanged);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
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
fn note(text: impl Into<gpui_kit::SharedString>, cx: &Context<SpamSettings>) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    said(text)
        .text_size(px(12.))
        .text_color(muted)
        .into_any_element()
}

impl SpamSettings {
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

impl SpamSettings {
    /// The button that forgets what was learned, while there is something to forget.
    fn forget_button(&self, known: &Known, cx: &mut Context<Self>) -> Option<AnyElement> {
        let empty = known.learned == Tally::default();
        if empty || matches!(self.learning, Learning::Running) {
            return None;
        }
        let label = if self.forgetting {
            strings::FORGET_SURE
        } else {
            strings::FORGET
        };
        let forget = cx.listener(|this: &mut Self, _, _, cx| this.forget(cx));
        let kind = ButtonKind::SecondaryDanger;
        let button = ActionButton::new("spam-forget", label, kind)
            .small()
            .on_click(forget);
        Some(div().flex().child(button).into_any_element())
    }
}

impl Render for SpamSettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let title = said(strings::SPAM_FILTER.get()).font_weight(FontWeight::MEDIUM);
        let mut section = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .pt(px(14.))
            .border_t_1()
            .border_color(c.line)
            .child(title)
            .child(note(strings::SPAM_LOCAL.get(), cx));
        if let Some(known) = &self.known {
            section = section
                .child(Self::state(known, cx))
                .child(self.switches(known, cx))
                .child(self.learning(cx))
                .children(self.forget_button(known, cx));
        }
        if self.failed || self.known.is_none() {
            section = section.child(
                div()
                    .id("spam-trouble")
                    .test_support()
                    .text_color(c.bad)
                    .child(said(strings::SPAM_FAILED.get())),
            );
        }
        section
    }
}
