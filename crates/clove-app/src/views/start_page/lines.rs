//! The important mails: the lines, the open one which unfolds and the one that folds away.

use clove_core::{
    Glance,
    mail::{Account, MessageKey},
};
use clove_store::Task;
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window,
    div, px,
};
use jiff::ZonedDateTime;

use super::{StartPage, draw::SIDE, words};
use crate::{
    components::{
        ActionButton, ButtonKind, Cascade, GUTTER, Inert, NORMAL, Scrolled, TaskMore, TaskRow,
        address_mark, arrived, folded,
    },
    glancing, strings,
};

/// A bit more than the open line is high, to fold away from.
const FOLDING: f32 = 200.;

impl StartPage {
    /// The important mails, which scroll where they do not fit.
    pub(super) fn lines(
        &self,
        now: &ZonedDateTime,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Scrolled {
        let open = self.open_line();
        let parts = Cascade::of("start-rows-in", 0, window, cx);
        let mut rows = Vec::new();
        for (at, task) in self.listed().iter().enumerate() {
            let unfolded = (open == Some(task.key)).then(|| {
                let id = ("task-unfold", u64::try_from(task.key.0).unwrap_or_default());
                arrived(id, NORMAL, window, cx)
            });
            // The line must stay in sight while it grows.
            if unfolded.is_some_and(|unfolded| unfolded < 1.) {
                self.scroll.scroll_to_item(at);
            }
            let row = self.line(task, unfolded, now, cx);
            rows.extend(row.map(|row| parts.part(at + 1, row).into_any_element()));
        }
        if let Some((at, row)) = self.folding_line(now, window, cx) {
            rows.insert(at.min(rows.len()), row);
        }
        let column = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pl(px(SIDE - 10.))
            .pr(px(SIDE - GUTTER))
            .children(rows);
        Scrolled::tracked("start-lines", column, &self.scroll).min_h_0()
    }

    /// The line that just left, while it folds away, and where it was.
    fn folding_line(
        &self,
        now: &ZonedDateTime,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(usize, AnyElement)> {
        let folding = self.folding.as_ref()?;
        let id = ("task-fold", folding.number);
        let left = 1. - arrived(id, NORMAL, window, cx);
        let unfolded = folding.open.then_some(1.);
        let row = self.line(&folding.task, unfolded, now, cx)?;
        let row = Inert::new(folded(row, left, FOLDING));
        Some((folding.at, row.into_any_element()))
    }

    /// A line, open if `unfolded` says how far.
    fn line(
        &self,
        task: &Task,
        unfolded: Option<f32>,
        now: &ZonedDateTime,
        cx: &mut Context<Self>,
    ) -> Option<TaskRow> {
        let account = |account: &&Account| account.id == task.account;
        let account = &self.accounts.iter().find(account)?.settings;
        let key = task.key;
        let sender = match task.from.shown_as() {
            "" => strings::NO_SENDER.get(),
            sender => sender,
        };
        let subject = match task.subject.as_str() {
            "" => strings::NO_SUBJECT.get(),
            subject => subject,
        };
        let date = words::line_date(task.deadline, task.received, now);
        let sign = address_mark(account.symbol, account.color, cx);
        let done = cx.listener(move |this: &mut Self, _, window, cx| {
            this.take_keys(window, cx);
            this.tick_off(key, cx);
        });
        let pick = cx.listener(move |this: &mut Self, _, window, cx| {
            this.take_keys(window, cx);
            this.open_task(key, cx);
        });
        let number = u64::try_from(key.0).unwrap_or_default();
        let title = format!("{sender}: {subject}");
        let row = TaskRow::new(
            number,
            (title, date),
            (sign, account.name.clone()),
            strings::TICK_OFF.get(),
            done,
            pick,
        );
        let more = unfolded.map(|unfolded| self.open_part(task, sender, unfolded, cx));
        Some(row.open(more))
    }

    fn open_part(
        &self,
        task: &Task,
        sender: &str,
        unfolded: f32,
        cx: &mut Context<Self>,
    ) -> TaskMore {
        let key = task.key;
        let reason = task
            .reason
            .and_then(|reason| words::reason_text(reason, sender));
        let reason = if task.returned {
            Some(strings::WHY_RETURNED.get().to_owned())
        } else {
            reason
        };
        let mut buttons = vec![
            Self::button("task-read", strings::READ_MAIL, key, Self::read, cx),
            Self::button("task-reply", strings::ANSWER, key, Self::reply, cx),
        ];
        buttons.extend(self.later_buttons(key, cx));
        buttons.push(Self::why_link(key, cx));
        let wanted = glancing::get(cx) == Glance::Shown;
        let opening = match task.sentence.as_ref().filter(|_| wanted) {
            Some(sentence) => {
                let (open, close) = (strings::QUOTE_OPEN.get(), strings::QUOTE_CLOSE.get());
                format!("{open}{sentence}{close}")
            }
            None => task.opening.clone(),
        };
        TaskMore {
            opening: opening.into(),
            reason: reason.map(SharedString::from),
            buttons,
            unfolded,
        }
    }

    fn button(
        id: &'static str,
        label: strings::Text,
        key: MessageKey,
        action: fn(MessageKey, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let click = cx.listener(move |_, _, _, cx| action(key, cx));
        let button = ActionButton::new(id, label.get(), ButtonKind::Secondary).on_click(click);
        button.into_any_element()
    }
}
