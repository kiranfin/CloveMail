//! Choosing the addresses the rules of one address are copied to.

use std::path::PathBuf;

use clove_core::mail::{Account, AccountId};
use clove_store::MailStore;
use gpui_kit::{
    App, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, base::TestSupportExt as _, div, px,
};

use crate::{
    components::{ActionButton, ButtonKind, CheckRow, Dialog, said},
    strings, theme,
};

/// The dialog is done with.
pub(crate) struct CopyDone {
    /// Rules were copied.
    pub(crate) copied: bool,
}

impl EventEmitter<CopyDone> for CopyDialog {}

pub(crate) struct CopyDialog {
    database: PathBuf,
    from: AccountId,
    /// The other addresses, and whether each is picked.
    to: Vec<(Account, bool)>,
    failed: bool,
    focus: FocusHandle,
}

impl CopyDialog {
    pub(crate) fn new(
        database: PathBuf,
        from: AccountId,
        others: Vec<Account>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            database,
            from,
            to: others.into_iter().map(|account| (account, false)).collect(),
            failed: false,
            focus,
        }
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let picked = self.to.iter().filter(|(_, picked)| *picked);
        let copied = MailStore::open(&self.database).and_then(|mut store| {
            for (account, _) in picked {
                store.copy_rules(self.from, account.id)?;
            }
            Ok(())
        });
        match copied {
            Ok(()) => cx.emit(CopyDone { copied: true }),
            Err(error) => {
                tracing::warn!(%error, "rules were not copied");
                self.failed = true;
                cx.notify();
            }
        }
    }
}

impl Render for CopyDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = cx.entity().downgrade();
        let cancel = move |_: &mut Window, cx: &mut App| {
            // The window is closing if the dialog is gone.
            let _ = close.update(cx, |_, cx| cx.emit(CopyDone { copied: false }));
        };
        let rows: Vec<_> = self
            .to
            .iter()
            .enumerate()
            .map(|(at, (account, picked))| {
                let flip = cx.listener(move |this: &mut Self, _, _, cx| {
                    this.to[at].1 = !this.to[at].1;
                    cx.notify();
                });
                let id = ("copy-to", u64::try_from(account.id.0).unwrap_or_default());
                CheckRow::new(id, account.settings.name.clone(), *picked, flip)
                    .detail(account.settings.address.as_str().to_owned())
            })
            .collect();
        let any = self.to.iter().any(|(_, picked)| *picked);
        let yes = ActionButton::new("copy-yes", strings::COPY_NOW, ButtonKind::Primary)
            .enabled(any)
            .on_click(cx.listener(|this: &mut Self, _, _, cx| this.copy(cx)));
        let no = ActionButton::new("copy-no", strings::CANCEL_FOLDER, ButtonKind::Secondary)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(CopyDone { copied: false })));
        let colors = &theme::current(cx).colors;
        let (muted, bad) = (colors.muted, colors.bad);
        let mut dialog = Dialog::new(strings::COPY_RULES, &self.focus, cancel)
            .child(div().flex().flex_col().gap(px(2.)).children(rows))
            .child(
                said(strings::COPY_NOTE.get())
                    .text_size(px(12.))
                    .text_color(muted),
            );
        if self.failed {
            let line = said(strings::RULE_NOT_SAVED.get())
                .id("copy-failed")
                .test_support();
            dialog = dialog.child(line.text_color(bad));
        }
        div().absolute().inset_0().child(dialog.buttons([yes, no]))
    }
}

impl Focusable for CopyDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
