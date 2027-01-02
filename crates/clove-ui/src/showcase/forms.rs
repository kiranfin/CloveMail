//! Fields, choices and everything that is ticked or picked.

use crate::{
    components::{
        CheckRow, Choice, ColorWheel, FieldState, PickGrid, Segmented, TextField, Tick, Tile,
        Tiles, accent_on_screen, field_state, form_block, form_row, provider_mark, swatch,
        tick_box,
    },
    theme,
};
use clove_core::mail::Provider;
use gpui_kit::{AnyElement, AppContext as _, Context, Entity, IntoElement as _, Window};

use super::{Showcase, block, columns, row, t};

pub struct State {
    name: Entity<FieldState>,
    address: Entity<FieldState>,
    wrong: Entity<FieldState>,
    choice: Choice<usize>,
    wheel: Entity<ColorWheel>,
    ticked: bool,
    picked: usize,
    tile: usize,
    unfolded: bool,
}

impl State {
    pub fn new(window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        let color = accent_on_screen(cx);
        let folders = [(0, "Posteingang"), (1, "Rechnungen"), (2, "Reisen")];
        Self {
            name: field_state("Kim Beispiel", false, window, cx),
            address: field_state("kim@example.de", false, window, cx),
            wrong: field_state("kim@", false, window, cx),
            choice: Choice::new(&folders, &1, |_: &mut Showcase, _, _, _| {}, window, cx),
            wheel: cx.new(|cx| ColorWheel::new(color, window, cx)),
            ticked: true,
            picked: 0,
            tile: 0,
            unfolded: false,
        }
    }
}

impl Showcase {
    pub(super) fn forms_page(&mut self, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        columns(
            vec![
                block(t("Felder", "Fields"), self.fields(), cx),
                block(t("Häkchen", "Ticks"), self.ticks(cx), cx),
                block(t("Schreiben", "Writing"), self.writing(cx), cx),
            ],
            vec![
                block(t("Auswahl", "Choices"), self.choices(cx), cx),
                block(
                    t("Eigene Farbe", "Own color"),
                    vec![self.forms.wheel.clone().into_any_element()],
                    cx,
                ),
            ],
        )
    }

    fn fields(&self) -> Vec<AnyElement> {
        let state = &self.forms;
        vec![
            TextField::new("name", t("Name", "Name"), &state.name)
                .note(t("Steht über deinen Mails.", "Shown on your mails."))
                .into_any_element(),
            TextField::new("address", t("Adresse", "Address"), &state.address)
                .in_row()
                .into_any_element(),
            TextField::new("wrong", t("Falsch", "Wrong"), &state.wrong)
                .wrong(true)
                .in_row()
                .into_any_element(),
            form_row(
                t("Ordner", "Folder"),
                state.choice.element("folder", t("Ordner", "Folder")),
            ),
            form_block(
                t("Gesperrt", "Locked"),
                state
                    .choice
                    .element_enabled("locked", t("Gesperrt", "Locked"), false),
            ),
        ]
    }

    fn ticks(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let flip = cx.listener(|this: &mut Self, _, _, cx| {
            this.forms.ticked ^= true;
            cx.notify();
        });
        let boxes = [Tick::Off, Tick::On, Tick::Partly]
            .map(|tick| tick_box(tick, false, cx))
            .into();
        vec![
            CheckRow::new(
                "remote",
                t("Bilder laden", "Load images"),
                self.forms.ticked,
                flip,
            )
            .detail(t("Nur bei bekannten Absendern", "Only from known senders"))
            .side("example.de")
            .into_any_element(),
            CheckRow::new("columns", "Studium", false, |_, _, _| {})
                .detail("studium@example.de")
                .in_columns()
                .into_any_element(),
            row(vec![
                CheckRow::new("inline", t("Ton", "Sound"), true, |_, _, _| {})
                    .inline()
                    .into_any_element(),
                CheckRow::new("off", t("Gesperrt", "Locked"), false, |_, _, _| {})
                    .inline()
                    .enabled(false)
                    .into_any_element(),
            ]),
            row(boxes),
        ]
    }

    fn choices(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let view = cx.entity().downgrade();
        let pick = move |picked, _: &mut Window, cx: &mut gpui_kit::App| {
            // The showcase is closing if it is gone.
            let _ = view.update(cx, |this, cx| {
                this.forms.picked = picked;
                cx.notify();
            });
        };
        let options = [
            (0, t("Alle", "All")),
            (1, t("Ungelesen", "Unread")),
            (2, t("Markiert", "Flagged")),
        ];
        vec![
            row(vec![
                Segmented::new("filter", &options, self.forms.picked, pick.clone())
                    .disabled(Some(2))
                    .into_any_element(),
            ]),
            Segmented::new("vertical", &options, self.forms.picked, pick)
                .vertical()
                .into_any_element(),
            self.tiles(cx),
            self.grid(cx),
        ]
    }

    fn grid(&self, cx: &mut Context<Self>) -> AnyElement {
        let providers = [
            (Provider::Gmx, "GMX"),
            (Provider::WebDe, "WEB.DE"),
            (Provider::ICloud, "iCloud"),
            (Provider::Yahoo, "Yahoo"),
        ];
        let tiles = providers
            .map(|(provider, name)| Tile {
                label: name.into(),
                picture: provider_mark(Some(provider), cx),
            })
            .into();
        let view = cx.entity().downgrade();
        let pick = move |at, _: &mut Window, cx: &mut gpui_kit::App| {
            // The showcase is closing if it is gone.
            let _ = view.update(cx, |this, cx| {
                this.forms.picked = at;
                cx.notify();
            });
        };
        PickGrid::new("grid", tiles, self.forms.picked, pick).into_any_element()
    }

    fn tiles(&self, cx: &mut Context<Self>) -> AnyElement {
        let colors = theme::current(cx).colors.addresses();
        let shown = if self.forms.unfolded { colors.len() } else { 4 };
        let tiles = colors[..shown]
            .iter()
            .map(|&color| Tile {
                label: t("Farbe der Adresse", "Address color").into(),
                picture: swatch(color),
            })
            .collect();
        let view = cx.entity().downgrade();
        let pick = move |tile, _: &mut Window, cx: &mut gpui_kit::App| {
            let _ = view.update(cx, |this, cx| {
                this.forms.tile = tile;
                cx.notify();
            });
        };
        let toggle = cx.listener(|this: &mut Self, _, _, cx| {
            this.forms.unfolded ^= true;
            cx.notify();
        });
        Tiles::new("colors", tiles, self.forms.tile, pick)
            .fold(
                "more-colors",
                t("Mehr Farben", "More colors"),
                self.forms.unfolded,
                toggle,
            )
            .into_any_element()
    }
}
