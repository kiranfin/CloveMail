//! What the dialog of a rule says about the mails the rule fits.

use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::{
    editor::{Looked, RuleEditor},
    preview::{Preview, Sample},
    sentence::day_count,
};
use crate::{components::said, strings, theme, views::inbox::date_label};

fn sample(sample: &Sample, at: usize, muted: gpui_kit::Rgba) -> AnyElement {
    let date = date_label(sample.received, &ZonedDateTime::now());
    let subject = if sample.subject.is_empty() {
        strings::NO_SUBJECT.get().to_owned()
    } else {
        sample.subject.clone()
    };
    let left = div()
        .flex_1()
        .min_w_0()
        .child(said(sample.from.shown_as().to_owned()).truncate())
        .child(said(subject).truncate().text_color(muted));
    div()
        .id(("sample", at))
        .test_support()
        .flex()
        .gap(px(10.))
        .px(px(10.))
        .child(left)
        .child(
            div()
                .flex_shrink_0()
                .text_color(muted)
                .flex()
                .flex_col()
                .items_end()
                .child(said(date))
                .child(said(strings::IN_INBOX.get())),
        )
        .into_any_element()
}

fn count_line(found: &Preview) -> String {
    match found.fits.len() {
        0 => strings::PREVIEW_NONE.get().to_owned(),
        1 => strings::PREVIEW_ONE.get().to_owned(),
        count => format!(
            "{}{count}{}",
            strings::PREVIEW_MANY_BEFORE,
            strings::PREVIEW_MANY_AFTER
        ),
    }
}

impl RuleEditor {
    pub(super) fn preview_block(&self, cx: &Context<Self>) -> AnyElement {
        let muted = theme::current(cx).colors.muted;
        let line = |text: SharedString| said(text).text_size(px(12.)).text_color(muted);
        let block = div()
            .id("rule-preview")
            .test_support()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(8.))
            .pt(px(10.))
            .border_t_1()
            .border_color(theme::current(cx).colors.line);
        let found = match &self.looked {
            Looked::Incomplete => {
                return block
                    .child(line(strings::PREVIEW_HINT.into()))
                    .into_any_element();
            }
            Looked::Running => {
                return block
                    .child(line(strings::PREVIEW_RUNNING.into()))
                    .into_any_element();
            }
            Looked::Failed => {
                return block
                    .child(line(strings::PREVIEW_FAILED.into()))
                    .into_any_element();
            }
            Looked::Ready(found) => found,
        };
        let samples = found.samples.iter().enumerate();
        let mut block = block
            .child(
                line(count_line(found).into())
                    .id("preview-count")
                    .test_support(),
            )
            .children(samples.map(|(at, one)| sample(one, at, muted)));
        if let Some(days) = found.deletes_after() {
            let text = format!("{}{}.", strings::APPLIED_DELETES, day_count(days));
            block = block.child(line(text.into()).id("preview-deletes").test_support());
        }
        if found.taken > 0 {
            let text = format!("{} {}", found.taken, strings::TAKEN);
            block = block.child(line(text.into()).id("preview-taken").test_support());
        }
        if found.unchecked > 0 {
            let text = format!("{} {}", found.unchecked, strings::NOT_LOADED);
            block = block.child(line(text.into()));
        }
        block.into_any_element()
    }
}
