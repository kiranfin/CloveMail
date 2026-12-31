//! How the dialog of a rule looks.

use gpui_kit::{
    AnyElement, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Styled as _, Window, base::TestSupportExt as _, div, px,
};

use super::{
    editor::{EditorDone, Looked, RuleEditor},
    editor_rows::{ConditionRow, DeedRow},
    form::{ConditionLine, DeedLine, Do, Kind},
};
use crate::{
    components::{ActionButton, ButtonKind, Dialog, IconButton, TextField, said},
    strings, theme,
};

const WIDTH: f32 = 600.;

fn number(prefix: &'static str, id: u64) -> gpui_kit::ElementId {
    (prefix, id).into()
}

fn condition_row(row: &ConditionRow, cx: &mut Context<RuleEditor>) -> AnyElement {
    let id = row.id;
    let remove = cx.listener(move |this: &mut RuleEditor, _, _, cx| {
        this.conditions.retain(|row| row.id != id);
        this.changed(cx);
    });
    let remove = IconButton::new(
        number("remove-condition", id),
        "close",
        strings::REMOVE_LINE,
        remove,
    );
    let kind = row
        .kind_choice
        .element(number("condition-kind", id), strings::CONDITION);
    let mut line = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(div().w(px(170.)).flex_shrink_0().child(kind));
    if row.kind.compares() {
        let compare = row
            .compare_choice
            .element(number("condition-compare", id), strings::COMPARE);
        line = line.child(div().w(px(120.)).flex_shrink_0().child(compare));
    }
    let value = div()
        .id(number("condition-value", id))
        .test_support()
        .flex_1()
        .min_w_0();
    let value = if row.kind.typed() {
        value.child(TextField::new("rule-value", strings::VALUE, &row.value).bare())
    } else {
        value
    };
    line.child(value).child(remove).into_any_element()
}

fn deed_row(row: &DeedRow, cx: &mut Context<RuleEditor>) -> AnyElement {
    let id = row.id;
    let remove = cx.listener(move |this: &mut RuleEditor, _, _, cx| {
        this.deeds.retain(|row| row.id != id);
        this.changed(cx);
    });
    let remove = IconButton::new(
        number("remove-deed", id),
        "close",
        strings::REMOVE_LINE,
        remove,
    );
    let what = row
        .what_choice
        .element(number("deed-kind", id), strings::DEED);
    let line = div().flex().items_center().gap(px(8.));
    // The words of a deadline need the room the folder would take.
    if row.what == Do::TrashAfter {
        let line = line
            .child(div().flex_1().min_w_0().child(what))
            .child(days_field(row, cx))
            .child(remove);
        let muted = theme::current(cx).colors.muted;
        let note = said(strings::DEADLINE_NOTE.get())
            .id(number("deed-note", id))
            .test_support()
            .text_size(px(12.))
            .text_color(muted);
        return div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(line)
            .child(note)
            .into_any_element();
    }
    let folder = div().flex_1().min_w_0();
    let folder = if row.what == Do::Move {
        let choice = row
            .folder_choice
            .element(number("deed-folder", id), strings::TARGET);
        folder.child(choice)
    } else {
        folder
    };
    line.child(div().w(px(200.)).flex_shrink_0().child(what))
        .child(folder)
        .child(remove)
        .into_any_element()
}

fn days_field(row: &DeedRow, cx: &Context<RuleEditor>) -> AnyElement {
    let unit = if row.days.read(cx).value().trim() == "1" {
        strings::ONE_DAY
    } else {
        strings::MANY_DAYS
    };
    let field = div()
        .id(number("deed-days", row.id))
        .test_support()
        .w(px(64.))
        .child(TextField::new("rule-days", strings::KEEP_DAYS_NAME, &row.days).bare());
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .child(field)
        .child(said(unit.get()))
        .into_any_element()
}

impl RuleEditor {
    fn buttons(&self, cx: &mut Context<Self>) -> Vec<ActionButton> {
        let save = if self.busy {
            strings::RULE_WORKING
        } else {
            strings::SAVE_RULE
        };
        let save = ActionButton::new("rule-save", save, ButtonKind::Primary)
            .on_click(cx.listener(|this: &mut Self, _, _, cx| this.save(false, cx)));
        let mut buttons = vec![save];
        let changes = match &self.looked {
            Looked::Ready(found) => found.changes(),
            _ => 0,
        };
        if changes > 0 {
            let label = match changes {
                1 => strings::APPLY_ONE.get().to_owned(),
                count => format!("{}{count}{}", strings::APPLY_BEFORE, strings::APPLY_AFTER),
            };
            let apply = ActionButton::new("rule-apply", label, ButtonKind::Secondary)
                .tooltip(strings::APPLY_HINT)
                .on_click(cx.listener(|this: &mut Self, _, _, cx| this.save(true, cx)));
            buttons.push(apply);
        }
        if self.editing.is_some() {
            let label = if self.sure {
                strings::DELETE_SURELY
            } else {
                strings::DELETE_RULE
            };
            let delete = ActionButton::new("rule-delete", label, ButtonKind::SecondaryDanger)
                .on_click(cx.listener(|this: &mut Self, _, _, cx| this.delete(cx)));
            buttons.push(delete);
        }
        let cancel =
            ActionButton::new("rule-cancel", strings::CANCEL_FOLDER, ButtonKind::Secondary)
                .on_click(cx.listener(|_, _, _, cx| cx.emit(EditorDone { changed: false })));
        buttons.push(cancel);
        buttons
    }

    fn form(&self, cx: &mut Context<Self>) -> AnyElement {
        let matching = self
            .matching_choice
            .element("rule-matching", strings::WHEN_LABEL);
        let head = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(said(strings::WHEN_LABEL.get()))
            .child(div().w(px(90.)).child(matching))
            .child(said(strings::MATCH_AFTER.get()));
        let conditions: Vec<_> = self
            .conditions
            .iter()
            .map(|r| condition_row(r, cx))
            .collect();
        let deeds: Vec<_> = self.deeds.iter().map(|r| deed_row(r, cx)).collect();
        div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .gap(px(10.))
            .child(head)
            .children(conditions)
            .child(div().flex().child(Self::add_condition_button(cx)))
            .child(said(strings::THEN_LABEL.get()).font_weight(FontWeight::MEDIUM))
            .children(deeds)
            .child(div().flex().child(Self::add_deed_button(cx)))
            .into_any_element()
    }

    fn add_condition_button(cx: &mut Context<Self>) -> ActionButton {
        let add = cx.listener(|this: &mut Self, _, window, cx| {
            let line = ConditionLine {
                kind: Kind::Subject,
                compare: clove_core::rules::Compare::Contains,
                value: String::new(),
            };
            this.add_condition(line, window, cx);
            this.changed(cx);
        });
        ActionButton::new(
            "add-condition",
            strings::ADD_CONDITION,
            ButtonKind::Secondary,
        )
        .icon("plus")
        .small()
        .on_click(add)
    }

    fn add_deed_button(cx: &mut Context<Self>) -> ActionButton {
        let act = cx.listener(|this: &mut Self, _, window, cx| {
            let line = DeedLine::new(Do::Read);
            this.add_deed(line, window, cx);
            this.changed(cx);
        });
        ActionButton::new("add-deed", strings::ADD_DEED, ButtonKind::Secondary)
            .icon("plus")
            .small()
            .on_click(act)
    }
}

impl Render for RuleEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = if self.editing.is_some() {
            strings::EDIT_TITLE
        } else if self.from_mail {
            strings::FROM_MAIL
        } else {
            strings::NEW_RULE
        };
        let close = cx.entity().downgrade();
        let cancel = move |_: &mut Window, cx: &mut gpui_kit::App| {
            // The window is closing if the editor is gone.
            let _ = close.update(cx, |_, cx| cx.emit(EditorDone { changed: false }));
        };
        let mut dialog = Dialog::new(title, &self.focus, cancel)
            .width(WIDTH)
            .child(self.form(cx))
            .child(self.preview_block(cx));
        if let Some(trouble) = self.trouble {
            let bad = theme::current(cx).colors.bad;
            let line = said(trouble.get())
                .id("rule-trouble")
                .test_support()
                .text_color(bad);
            dialog = dialog.child(line);
        }
        let buttons = self.buttons(cx);
        div().absolute().inset_0().child(dialog.buttons(buttons))
    }
}
