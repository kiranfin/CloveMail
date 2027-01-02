//! The side panel, tabs, panels and what scrolls.

use crate::{
    components::{
        ActionButton, AttachmentChip, ButtonKind, DragChip, FolderLine, GroupHeading, IconButton,
        Limits, LoadingRow, MailLines, MailRow, NavEntry, OutboxRow, PanelHeading, Scrolled, Split,
        TabActions, TabItem, group_divider, icon, panel, progress_bar, spoken, tab_strip, told,
    },
    theme,
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement as _,
    ParentElement as _, ScrollHandle, Styled as _, div, point, px,
};

use super::{Showcase, block, columns, row, t};

pub struct State {
    chip: Entity<DragChip>,
    tabs: ScrollHandle,
    folded: bool,
    share: f32,
}

impl State {
    pub fn new(cx: &mut Context<Showcase>) -> Self {
        Self {
            chip: cx.new(|_| DragChip::new("Miriam Vogt", point(px(0.), px(0.)))),
            tabs: ScrollHandle::new(),
            folded: false,
            share: 0.5,
        }
    }
}

impl Showcase {
    pub(super) fn lists_page(&mut self, cx: &mut Context<Self>) -> AnyElement {
        columns(
            vec![
                block(t("Seitenleiste", "Side panel"), self.entries(cx), cx),
                block(t("Ordner verwalten", "Manage folders"), folder_lines(), cx),
                block(
                    t("Wird gezogen", "Being dragged"),
                    vec![
                        self.lists.chip.clone().into_any_element(),
                        progress_bar(0.4, cx),
                    ],
                    cx,
                ),
            ],
            vec![
                block(t("Mailzeilen", "Mail rows"), mail_rows(cx), cx),
                block(t("Anhang", "Attachment"), vec![attachment()], cx),
                block(t("Ausgang", "Outbox"), vec![outgoing(cx)], cx),
                block("Tabs", vec![self.tabs(cx)], cx),
                block(t("Flächen", "Panels"), vec![self.panels(cx)], cx),
            ],
        )
    }

    fn entries(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let c = theme::current(cx).colors.clone();
        let entry = |id: &'static str, glyph, color, label: &'static str| {
            NavEntry::new(id, icon(glyph, color), label, |_, _, _| {})
        };
        let fold = cx.listener(|this: &mut Self, _, _, cx| {
            this.lists.folded ^= true;
            cx.notify();
        });
        vec![
            entry("e-start", "start", c.accent, "Start")
                .current(true)
                .into_any_element(),
            entry("e-inbox", "inbox", c.text, t("Posteingang", "Inbox"))
                .count(4)
                .into_any_element(),
            GroupHeading::new(
                "e-group",
                t("Adressen", "Addresses"),
                self.lists.folded,
                fold,
            )
            .into_any_element(),
            entry("e-private", "start", c.addr_koralle, "Privat")
                .detail(Some("kim@example.org".into()))
                .count(3)
                .fold(true, |_, _, _| {})
                .into_any_element(),
            entry(
                "e-bills",
                "receipt",
                c.addr_koralle,
                t("Rechnungen", "Bills"),
            )
            .depth(1)
            .into_any_element(),
            entry("e-cursor", "cap", c.addr_blau, "Studium")
                .listed(true)
                .into_any_element(),
            group_divider(cx).into_any_element(),
            row(vec![
                div()
                    .w(px(30.))
                    .child(entry("e-narrow", "code", c.addr_ocker, "Projekte").icon_only(true))
                    .into_any_element(),
            ]),
        ]
    }

    fn tabs(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = &theme::current(cx).colors;
        let tab = |label: &'static str, glyph, color, current, unsaved| TabItem {
            label: label.into(),
            mark: Some((glyph, color)),
            state: t("Geöffnete Mail", "Open mail").into(),
            current,
            unsaved,
        };
        let tabs = vec![
            tab("Silvester", "start", c.addr_koralle, true, false),
            tab("Klausur", "cap", c.addr_blau, false, false),
            tab("Entwurf", "code", c.addr_ocker, false, true),
        ];
        let actions = TabActions {
            show: Box::new(|_, _, _| {}),
            close: Box::new(|_, _, _| {}),
            menu: Box::new(|_, _, _, _| {}),
            move_to: Box::new(|_, _, _, _| {}),
            close_label: t("Tab schließen", "Close tab").into(),
        };
        tab_strip(tabs, &self.lists.tabs, actions, cx)
    }

    fn panels(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        let resize = move |share, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
            let _ = view.update(cx, |this, cx| {
                this.lists.share = share;
                cx.notify();
            });
        };
        let limits = Limits {
            sized: (140., 600.),
            rest: 140.,
        };
        let split = Split::columns("split", self.lists.share, limits, mail_list(cx), other(cx))
            .on_resize(resize);
        div().h(px(300.)).child(split).into_any_element()
    }
}

/// A row that looks like spam with its folder, an unread one, one without the color of an address
/// and the chosen one with the keyboard on it.
fn mail_rows(cx: &gpui_kit::App) -> Vec<AnyElement> {
    let c = &theme::current(cx).colors;
    let row = |number: usize, sender: &'static str, subject: &'static str| {
        let lines = MailLines {
            sender: sender.into(),
            person: sender.into(),
            subject: subject.into(),
            date: "08:04".into(),
            address: "Privat".into(),
            mark: (number != 2).then_some((c.addr_koralle, "cap")),
            folder: (number == 4).then(|| "Spam".into()),
        };
        MailRow::new(("row", number), lines, |_, _, _| {})
    };
    let new = row(
        1,
        "Miriam Vogt",
        t("Wer bringt was mit?", "Who brings what?"),
    );
    let read = row(
        2,
        "Tom Hartwig",
        t("Fotos von der Wanderung", "Photos of the hike"),
    );
    let chosen = row(
        3,
        "Lea Brandt",
        t("Angebot ist freigegeben", "Offer approved"),
    );
    let spam = row(4, "Gewinnzentrale", t("Du hast gewonnen", "You have won"));
    let ticked = row(5, "Jonas Reif", t("Termin am Freitag", "Meeting on Friday"));
    vec![
        ticked
            .tickable(Some(true))
            .selected(true, false)
            .into_any_element(),
        spam.spam(true, t("Sieht nach Spam aus", "Looks like spam"))
            .into_any_element(),
        new.unread(true, t("Ungelesen", "Unread"))
            .into_any_element(),
        read.into_any_element(),
        chosen.selected(true, true).into_any_element(),
        LoadingRow::new(t("Weitere Mails werden geladen", "Loading more mail")).into_any_element(),
    ]
}

/// The inbox, which cannot be hidden, a favorite and a hidden folder below it.
fn folder_lines() -> Vec<AnyElement> {
    let nothing = |_: &gpui_kit::ClickEvent, _: &mut gpui_kit::Window, _: &mut gpui_kit::App| {};
    vec![
        FolderLine::new(1, "inbox", t("Eingang", "Inbox"))
            .shows(true, None::<fn(&_, &mut _, &mut _)>)
            .arrows(None::<fn(&_, &mut _, &mut _)>, Some(nothing))
            .star(false, nothing)
            .menu(|_, _, _| {})
            .into_any_element(),
        FolderLine::new(2, "folder", t("Reisen", "Travel"))
            .shows(true, Some(nothing))
            .arrows(Some(nothing), None::<fn(&_, &mut _, &mut _)>)
            .star(true, nothing)
            .menu(|_, _, _| {})
            .into_any_element(),
        FolderLine::new(3, "folder", t("Italien", "Italy"))
            .depth(1)
            .shows(false, Some(nothing))
            .star(false, nothing)
            .menu(|_, _, _| {})
            .into_any_element(),
    ]
}

fn attachment() -> AnyElement {
    let chip = AttachmentChip::new(
        "file",
        t("Jahresabrechnung_2026.pdf", "Annual_statement_2026.pdf"),
        "214 KB",
        t("Anhang öffnen", "Open attachment"),
        |_, _, _| {},
    );
    let save = IconButton::new(
        "sample-save",
        "download",
        t("Anhang speichern", "Save attachment"),
        |_, _, _| {},
    );
    let written =
        AttachmentChip::still("sample-file", "Plan.pdf", "48 KB").beside(IconButton::new(
            "sample-remove",
            "close",
            t("Entfernen", "Remove"),
            |_, _, _| {},
        ));
    div()
        .flex()
        .flex_wrap()
        .gap(px(8.))
        .child(chip.beside(save))
        .child(written)
        .into_any_element()
}

/// A panel with rows that scroll; each row is read as one sentence.
fn mail_list(cx: &gpui_kit::App) -> AnyElement {
    let rows = (1..=20_usize).map(|number| {
        let subject = format!("{} {number}", t("Betreff", "Subject"));
        let said = spoken(["Miriam Vogt", subject.as_str()]);
        let row = div()
            .id(("mail", number))
            .h(px(26.))
            .flex_shrink_0()
            .px(px(8.));
        told(row, said).child(subject)
    });
    let list = div().flex().flex_col().children(rows);
    let heading = PanelHeading {
        icon: "inbox",
        title: t("Posteingang", "Inbox").into(),
        active: true,
        tools: vec![
            IconButton::new("refresh", "more", t("Mehr", "More"), |_, _, _| {}).into_any_element(),
        ],
    };
    let body = Scrolled::column("mails", list).size_full();
    panel("list-panel", heading, body, t("20 Mails", "20 mails"), cx)
}

/// The panel beside it, which keys and menus do not apply to.
fn other(cx: &gpui_kit::App) -> AnyElement {
    let heading = PanelHeading {
        icon: "archive",
        title: t("Archiv", "Archive").into(),
        active: false,
        tools: Vec::new(),
    };
    panel("other-panel", heading, div(), t("Leer", "Empty"), cx)
}

/// A mail of the outbox that did not go out.
fn outgoing(cx: &gpui_kit::App) -> AnyElement {
    let button = |id, label| ActionButton::new(id, label, ButtonKind::Secondary).small();
    let why = t(
        "Der Server lehnt die Mail ab.",
        "The server refuses the mail.",
    );
    OutboxRow::new(
        "outgoing",
        icon("mail", theme::current(cx).colors.accent),
        "max@example.org",
        t("Urlaub", "Holiday"),
        why,
    )
    .bad(true)
    .action(button("again", t("Noch einmal", "Try again")))
    .action(button("edit", t("Bearbeiten", "Edit")))
    .into_any_element()
}
