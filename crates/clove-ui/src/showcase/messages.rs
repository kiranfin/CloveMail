//! What tells the user something: messages, empty and failed states, dialogs and menus.

use std::rc::Rc;

use crate::{
    components::{
        ActionButton, Attached, ButtonKind, Dialog, GlanceCard, Link, MailView, MenuItem, MenuLine,
        MessageKind, Modal, OpenMenu, TOASTS_LOW, avatar, banner, floating, message, notice, said,
        state_screen, toast, toasts,
    },
    strings,
};
use clove_core::mail_html;
use gpui_kit::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, div, px,
};

use super::{Showcase, block, columns, row, t};

pub struct State {
    dialog: FocusHandle,
    asking: bool,
    large: FocusHandle,
    enlarged: bool,
    menu: Option<OpenMenu>,
}

impl State {
    pub fn new(cx: &mut Context<Showcase>) -> Self {
        Self {
            dialog: cx.focus_handle(),
            asking: false,
            large: cx.focus_handle(),
            enlarged: false,
            menu: None,
        }
    }
}

pub fn page(cx: &mut Context<Showcase>) -> AnyElement {
    columns(
        vec![
            block(t("Fragen", "Questions"), questions(cx), cx),
            block(
                t("Dialog und Menü", "Dialog and menu"),
                vec![openers(cx)],
                cx,
            ),
            block(t("Kurze Meldung", "Short word"), vec![short_word(cx)], cx),
            block(t("Gelesene Mail", "Read mail"), read_mail(cx), cx),
        ],
        vec![block(
            t("Laden, leer, Fehler", "Loading, empty, error"),
            states(cx),
            cx,
        )],
    )
}

impl Showcase {
    /// The windows and the menu, while they are open.
    pub(super) fn overlays(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut shown = Vec::new();
        if self.messages.enlarged {
            shown.push(self.large(cx));
        }
        if let Some(menu) = &self.messages.menu {
            shown.push(menu.element());
        }
        if self.messages.asking {
            shown.push(self.dialog(cx));
        }
        shown
    }

    fn large(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        let close = move |_: &mut gpui_kit::Window, cx: &mut App| {
            // The showcase is closing if it is gone.
            let _ = view.update(cx, |this, cx| {
                this.messages.enlarged = false;
                cx.notify();
            });
        };
        let words = said(t(
            "Für das, was eine eigene Seite ist, etwa die Einstellungen.",
            "For what is a page of its own, such as the settings.",
        ));
        Modal::new(t("Einstellungen", "Settings"), &self.messages.large, close)
            .child(div().p(px(16.)).child(words))
            .into_any_element()
    }

    fn dialog(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        let close = move |_: &mut gpui_kit::Window, cx: &mut App| {
            // The showcase is closing if it is gone.
            let _ = view.update(cx, |this, cx| {
                this.messages.asking = false;
                cx.notify();
            });
        };
        let by_button = close.clone();
        let title = t("Ordner löschen?", "Delete folder?");
        Dialog::new(title, &self.messages.dialog, close)
            .width(440.)
            .child(said(t(
                "Die 12 Mails darin kommen in den Papierkorb.",
                "The 12 mails in it move to the trash.",
            )))
            .buttons([
                ActionButton::new("delete", t("Löschen", "Delete"), ButtonKind::Danger),
                ActionButton::new("keep", t("Behalten", "Keep"), ButtonKind::Secondary)
                    .on_click(move |_, window, cx| by_button(window, cx)),
            ])
            .into_any_element()
    }
}

/// The buttons that open the windows and the menu.
fn openers(cx: &mut Context<Showcase>) -> AnyElement {
    let ask = cx.listener(|this: &mut Showcase, _, window, cx| {
        this.messages.asking = true;
        this.messages.dialog.focus(window, cx);
        cx.notify();
    });
    let open = cx.listener(
        |this: &mut Showcase, event: &gpui_kit::ClickEvent, window, cx| {
            let menu = OpenMenu::new(
                menu_lines(),
                Some(event.position()),
                |this: &mut Showcase, cx| {
                    this.messages.menu = None;
                    cx.notify();
                },
                window,
                cx,
            );
            this.messages.menu = Some(menu);
            cx.notify();
        },
    );
    let enlarge = cx.listener(|this: &mut Showcase, _, window, cx| {
        this.messages.enlarged = true;
        this.messages.large.focus(window, cx);
        cx.notify();
    });
    row(vec![
        ActionButton::new("ask", t("Fragen …", "Ask …"), ButtonKind::Secondary)
            .on_click(ask)
            .into_any_element(),
        ActionButton::new("menu", t("Menü …", "Menu …"), ButtonKind::Secondary)
            .on_click(open)
            .into_any_element(),
        ActionButton::new("large", t("Fenster …", "Window …"), ButtonKind::Secondary)
            .on_click(enlarge)
            .into_any_element(),
    ])
}

fn menu_lines() -> Vec<MenuLine> {
    let item = |label: &'static str| MenuItem::new(label, |_, _| {});
    vec![
        MenuLine::Heading(t("Mail", "Mail").into()),
        MenuLine::Item(item(t("Antworten", "Reply")).shortcut(Some("R".into()))),
        MenuLine::Item(item(t("Markiert", "Flagged")).checked(true)),
        MenuLine::Item(item(t("Verschieben", "Move")).enabled(false)),
        MenuLine::Separator,
        MenuLine::Submenu(
            strings::LANGUAGE.into(),
            vec![MenuLine::Item(item(strings::LANGUAGE_GERMAN))].into(),
        ),
    ]
}

fn questions(cx: &App) -> Vec<AnyElement> {
    let text = |words: &'static str| said(words).into_any_element();
    vec![
        message(
            MessageKind::Question,
            t("Bilder laden?", "Load images?"),
            vec![text(t(
                "Der Absender erfährt dann, dass du die Mail gelesen hast.",
                "The sender then learns that you have read the mail.",
            ))],
            cx,
        ),
        message(
            MessageKind::Warning,
            t("Anhang fehlt?", "Attachment missing?"),
            vec![text(t(
                "Im Text steht etwas von einem Anhang.",
                "The text mentions an attachment.",
            ))],
            cx,
        ),
    ]
}

/// The toast over a card of its own, as it lies over a window.
fn short_word(cx: &App) -> AnyElement {
    let undo = ActionButton::new("undo", t("Rückgängig", "Undo"), ButtonKind::Secondary);
    let word = toast("moved", t("Mail archiviert", "Mail archived"), Some(undo));
    div()
        .relative()
        .h(px(90.))
        .child(floating(cx).p(px(10.)).child(t("Darunter", "Below")))
        .child(toasts([word], TOASTS_LOW))
        .into_any_element()
}

/// The parts of the reader: sender, a line about the mail and a mail of each kind.
fn read_mail(cx: &App) -> Vec<AnyElement> {
    let load = Link::new("load", strings::LOAD_PICTURES.get(), |_, _, _| {});
    let line = strings::PICTURES_BLOCKED.get();
    let html = "<p style=\"text-align:center\"><b>Newsletter</b></p>\
        <img src=\"https://example.com/a.png\" alt=\"Bild\">\
        <a href=\"https://example.com\" style=\"background:#2f6f4f\">Button</a>";
    let view = |document| MailView::new(Rc::new(document), Rc::new(Attached::new()));
    let table = "<style>td { border-top: 1px solid #d1d9e0; padding: 6px } .sum { text-align: right }\
        </style><table width=\"100%\" cellspacing=\"0\"><tr><td>Notebook</td><td class=sum>9,80</td></tr>\
        <tr><td>Fountain pen</td><td class=sum>24,00</td></tr></table>";
    let plain = "Text, https://example.com\n> Zitat";
    vec![
        avatar("Stadtwerke Lindenau", cx),
        banner("blocked", "image", line, Some(load.into_any_element()), cx),
        GlanceCard::new(
            [t(
                "Bitte überweisen Sie den Betrag von 184,90 EUR bis zum 6. März.",
                "Please pay the amount of 184.90 EUR by 6 March.",
            )
            .into()],
            |_, _, _| {},
        )
        .into_any_element(),
        // Two mails on one page need ids around them, or their parts would share them.
        div()
            .id("html-mail")
            .child(view(mail_html::parse(html)))
            .into_any_element(),
        div()
            .id("table-mail")
            .child(view(mail_html::parse(table)))
            .into_any_element(),
        div()
            .id("plain-mail")
            .child(view(mail_html::from_plain(plain)).plain())
            .into_any_element(),
    ]
}

fn states(cx: &App) -> Vec<AnyElement> {
    let frame = |inner: AnyElement| {
        div()
            .h(px(170.))
            .flex()
            .flex_col()
            .child(inner)
            .into_any_element()
    };
    let retry = ActionButton::new("retry", t("Nochmal", "Try again"), ButtonKind::Primary);
    vec![
        frame(notice(t("Lädt …", "Loading …"), false, None, cx)),
        frame(state_screen(
            "empty",
            None,
            strings::NO_ADDRESS,
            [strings::NO_ADDRESS_DETAIL.into()],
            Vec::new(),
            cx,
        )),
        frame(state_screen(
            "failed",
            None,
            t("Keine Verbindung", "No connection"),
            [t("Der Server antwortet nicht.", "The server does not answer.").into()],
            vec![retry],
            cx,
        )),
        frame(notice(t("Nicht gefunden", "Not found"), true, None, cx)),
    ]
}
