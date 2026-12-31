//! One rule of the page and one entry of its log.

use clove_core::{
    mail::{Action, FolderId},
    rules::Rule,
};
use clove_store::{Folder, Logged};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement as _, ParentElement as _,
    SharedString, Styled as _, base::TestSupportExt as _, div, px,
};
use jiff::ZonedDateTime;

use super::{
    page::{Read, RuleAsked, RulesPage},
    sentence::{day_count, sentence},
};
use crate::{
    components::{ActionButton, ButtonKind, IconButton, RuleLine, Switch, said},
    strings, theme,
    views::inbox::{date_label, folder_title},
};

/// Why a rule does not run, if its folder went.
fn paused(rule: &Rule, folders: &[Folder]) -> Option<SharedString> {
    let folders: Vec<FolderId> = folders
        .iter()
        .filter(|folder| folder.selectable)
        .map(|folder| folder.id)
        .collect();
    rule.is_broken(&folders)
        .then(|| match &rule.definition.folder {
            Some(name) => {
                format!("{}{name}{}", strings::PAUSED_BEFORE, strings::PAUSED_AFTER).into()
            }
            None => strings::PAUSED.into(),
        })
}

impl RulesPage {
    fn arrow(&self, rule: &Rule, earlier: bool, cx: &mut Context<Self>) -> IconButton {
        let (id, account) = (rule.id, self.account.id);
        let number = u64::try_from(id.0).unwrap_or_default();
        let (name, glyph, label) = if earlier {
            ("rule-up", "up", strings::RULE_EARLIER)
        } else {
            ("rule-down", "down", strings::RULE_LATER)
        };
        let act = cx.listener(move |this: &mut Self, _, _, cx| {
            this.change(cx, |store| store.move_rule(account, id, earlier));
        });
        IconButton::new((name, number), glyph, label, act)
    }

    pub(super) fn line(
        &self,
        at: usize,
        rule: &Rule,
        read: &Read,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (id, on) = (rule.id, rule.enabled);
        let number = u64::try_from(id.0).unwrap_or_default();
        let switch = cx.listener(move |this: &mut Self, _, _, cx| {
            this.change(cx, |store| store.switch_rule(id, !on));
        });
        let up = self.arrow(rule, true, cx).enabled(at > 0);
        let down = self
            .arrow(rule, false, cx)
            .enabled(at + 1 < read.rules.len());
        let edited = rule.clone();
        let edit = ActionButton::new(
            ("rule-edit", number),
            strings::EDIT_RULE,
            ButtonKind::Secondary,
        )
        .on_click(cx.listener(move |_, _, _, cx| cx.emit(RuleAsked::Edit(edited.clone()))));
        RuleLine::new(
            ("rule", number),
            at + 1,
            sentence(&rule.definition, &read.folders),
        )
        .warning(paused(rule, &read.folders))
        .control(Switch::new(
            ("rule-switch", number),
            strings::RULE_ON,
            on,
            switch,
        ))
        .control(up)
        .control(down)
        .control(edit)
        .into_any_element()
    }
}

fn done_words(logged: &Logged, subject: &str, folders: &[Folder]) -> String {
    let folder = |to: FolderId| {
        let found = folders.iter().find(|folder| folder.id == to);
        found.map_or_else(
            || strings::SOME_FOLDER.get().to_owned(),
            |folder| folder_title(folder).to_string(),
        )
    };
    let moved = |to: String| {
        format!(
            "{}{to}{}",
            strings::DID_MOVE_BEFORE,
            strings::DID_MOVE_AFTER
        )
    };
    let what = match logged.action {
        Action::MoveTo(to) => moved(folder(to)),
        Action::SetSeen(_) => strings::DID_READ.get().to_owned(),
        Action::Star => strings::DID_STAR.get().to_owned(),
        Action::Trash => strings::DID_TRASH.get().to_owned(),
        Action::TrashFor(days) => format!("{}{}", strings::DID_TRASH_BEFORE, day_count(days)),
        Action::SetImportant(true) => strings::DID_IMPORTANT.get().to_owned(),
        Action::SetImportant(false) => strings::DID_NOT_IMPORTANT.get().to_owned(),
        Action::Archive => moved(strings::FOLDER_ARCHIVE.get().to_owned()),
    };
    format!("„{subject}“ {what}")
}

pub(super) fn entry(
    at: usize,
    one: &(Logged, Option<String>),
    read: &Read,
    cx: &Context<RulesPage>,
) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (logged, subject) = one;
    let subject = match subject {
        Some(subject) if subject.is_empty() => strings::NO_SUBJECT.get(),
        Some(subject) => subject,
        None => strings::MAIL_NOT_HERE.get(),
    };
    let place = read.rules.iter().position(|rule| rule.id == logged.rule);
    let rule = match place {
        Some(place) => format!("{} {}", strings::RULE_NUMBER, place + 1),
        None => strings::RULE_GONE.get().to_owned(),
    };
    div()
        .id(("logged", at))
        .test_support()
        .flex()
        .gap(px(12.))
        .py(px(6.))
        .px(px(4.))
        .border_b_1()
        .border_color(c.line)
        .child(
            said(date_label(logged.at, &ZonedDateTime::now()))
                .w(px(80.))
                .flex_shrink_0()
                .text_color(c.muted),
        )
        .child(
            said(done_words(logged, subject, &read.folders))
                .flex_1()
                .min_w_0()
                .truncate(),
        )
        .child(said(rule).flex_shrink_0().text_color(c.muted))
        .into_any_element()
}
