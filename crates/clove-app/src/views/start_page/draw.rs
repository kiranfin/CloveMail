//! The page with its lines: greeting, what the sync says, the codes, the important mails and
//! the picture at the foot.

use clove_core::{
    Glance,
    mail::{Account, MessageKey},
};
use clove_store::{LoginLine, Task, Today};
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _,
    ObjectFit, ParentElement as _, SharedString, Styled as _, StyledImage as _,
    base::TestSupportExt as _, div, img, prelude::FluentBuilder as _, px,
};
use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};

use super::{StartPage, words};
use crate::{
    assets::scene_path,
    components::{
        ActionButton, ButtonKind, CodeLine, GUTTER, Link, Scrolled, TaskMore, TaskRow,
        address_mark, said,
    },
    glancing, strings, theme,
};

/// Height of the picture at the foot of the page.
pub(super) const SCENE_HEIGHT: f32 = 170.;
/// The room at the sides.
const SIDE: f32 = 24.;
/// Codes that are listed at most.
const CODES: usize = 3;

/// The time where the user is.
pub(in crate::views) fn local(second: i64) -> ZonedDateTime {
    let time = Timestamp::from_second(second).unwrap_or_default();
    time.to_zoned_datetime(TimeZone::system())
}

/// The picture of the chosen scene, if there is one.
pub(super) fn picture(cx: &App) -> Option<gpui_kit::Img> {
    let theme = theme::current(cx);
    let path = scene_path(theme.appearance.scene, &theme.colors)?;
    let picture = img(path)
        .w_full()
        .h(px(SCENE_HEIGHT))
        .flex_shrink_0()
        .object_fit(ObjectFit::Cover);
    Some(picture)
}

/// The greeting with the date and, while something matters, how much.
pub(super) fn header(now: &ZonedDateTime, count: Option<String>, cx: &App) -> Div {
    let muted = theme::current(cx).colors.muted;
    let date = words::today_in_words(now);
    let line = match count {
        Some(count) => format!("{date}. {count}"),
        None => format!("{date}."),
    };
    div()
        .flex_shrink_0()
        .px(px(SIDE))
        .pt(px(28.))
        .pb(px(14.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            said(words::greeting(now).get())
                .text_size(px(24.))
                .line_height(px(30.))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(said(line).text_color(muted))
}

impl StartPage {
    pub(super) fn content(&self, today: &Today, cx: &mut Context<Self>) -> AnyElement {
        let now = local(self.clock.now(cx));
        let others = !today.waiting.is_empty();
        let count = words::how_many(today.tasks.len(), others);
        let header = header(&now, count, cx);
        let notes = self.notes(today, &now, cx);
        if today.tasks.is_empty() && today.codes.is_empty() {
            return div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(header)
                .children(notes)
                .child(self.empty(today, cx))
                .children(picture(cx))
                .into_any_element();
        }
        let codes = today.codes.iter().take(CODES);
        let codes: Vec<_> = codes.map(|code| self.code(code, cx)).collect();
        let codes = (!codes.is_empty()).then(|| {
            div()
                .flex_shrink_0()
                .px(px(SIDE))
                .pb(px(10.))
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(codes)
        });
        // The picture takes what is left, and gives way when there is nothing.
        let foot = div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .justify_end()
            .overflow_hidden()
            .children(picture(cx));
        div()
            .id("start-list")
            .test_support()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(header)
            .children(notes)
            .children(codes)
            .child(self.lines(&now, cx))
            .children(self.more(today, cx))
            .child(foot)
            .into_any_element()
    }

    /// The important mails, which scroll where they do not fit.
    fn lines(&self, now: &ZonedDateTime, cx: &mut Context<Self>) -> Scrolled {
        let open = self.open_line();
        let rows: Vec<_> = self
            .listed()
            .iter()
            .filter_map(|task| self.line(task, open == Some(task.key), now, cx))
            .collect();
        let column = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pl(px(SIDE - 10.))
            .pr(px(SIDE - GUTTER))
            .children(rows);
        Scrolled::tracked("start-lines", column, &self.scroll).min_h_0()
    }

    fn line(
        &self,
        task: &Task,
        open: bool,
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
        Some(row.open(open.then(|| self.open_part(task, sender, cx))))
    }

    fn open_part(&self, task: &Task, sender: &str, cx: &mut Context<Self>) -> TaskMore {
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

    /// The way to the lines beyond the first ones.
    fn more(&self, today: &Today, cx: &mut Context<Self>) -> Option<Div> {
        if today.tasks.len() <= clove_core::today::LISTED {
            return None;
        }
        let label = if self.all {
            strings::SHOW_FEWER
        } else {
            strings::SHOW_ALL
        };
        let show = cx.listener(|this: &mut Self, _, _, cx| this.show_all(cx));
        let link = Link::new("start-all", label.get(), show);
        Some(div().flex_shrink_0().px(px(SIDE)).flex().child(link))
    }

    fn code(&self, code: &LoginLine, cx: &mut Context<Self>) -> CodeLine {
        let number = u64::try_from(code.key.0).unwrap_or_default();
        let from = format!("{} {}", strings::CODE_FROM, code.from.shown_as());
        let secret = code.code.clone();
        let copy = cx.listener(move |_, _, _, cx| Self::copy(&secret, cx));
        let copy = ActionButton::new(
            ("copy-code", number),
            strings::COPY_CODE.get(),
            ButtonKind::Secondary,
        )
        .on_click(copy);
        let age = words::age(self.clock.now(cx) - code.received);
        CodeLine::new(
            ("code", number),
            from,
            words::grouped(&code.code),
            age,
            copy,
        )
    }

    /// What the sync says about the addresses, and that a tick was not saved.
    fn notes(&self, today: &Today, now: &ZonedDateTime, cx: &App) -> Option<AnyElement> {
        let lines = self.status_lines(today, now);
        let failed = self.not_saved.then_some(strings::ACTION_FAILED);
        if lines.is_empty() && failed.is_none() {
            return None;
        }
        let c = &theme::current(cx).colors;
        let lines = lines.into_iter().map(said);
        let failed = failed.map(|text| said(text.get()).text_color(c.bad));
        let notes = div()
            .id("start-sync")
            .test_support()
            .flex_shrink_0()
            .px(px(SIDE))
            .pb(px(10.))
            .text_size(px(12.))
            .text_color(c.muted)
            .children(lines)
            .when_some(failed, gpui_kit::ParentElement::child);
        Some(notes.into_any_element())
    }
}
