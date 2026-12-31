//! A mood as a small picture of the app in its own colors, typeface and scene.

use clove_core::Appearance;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, FontWeight, InteractiveElement as _, IntoElement, ObjectFit,
    ParentElement as _, RenderOnce, SharedString, Styled as _, StyledImage as _, Window,
    base::Button, div, img, px,
};

use crate::{
    assets::scene_path,
    strings,
    theme::{self, Palette, Radii},
};

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Height of the small picture and of the whole tile.
const PICTURE: f32 = 90.;
const TILE: f32 = 134.;

/// One mood to choose. `name` stands below the picture.
#[derive(IntoElement)]
pub struct MoodTile {
    id: ElementId,
    name: SharedString,
    look: Appearance,
    chosen: bool,
    on_click: ClickHandler,
}

impl MoodTile {
    /// A tile that shows `look`.
    pub fn new(
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        look: Appearance,
        chosen: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            look,
            chosen,
            on_click: Box::new(on_click),
        }
    }
}

/// The greeting and two bars as buttons, above the scene.
fn picture(look: &Appearance, colors: &Palette) -> Div {
    let radius = px(Radii::of(look.corners).control);
    let bar = |width: f32, color| div().w(px(width)).h(px(10.)).rounded(radius).bg(color);
    let scene = scene_path(look.scene, colors).map(|path| {
        img(path)
            .absolute()
            .left_0()
            .bottom_0()
            .w_full()
            .h(px(46.))
            .rounded(radius)
            .object_fit(ObjectFit::Cover)
    });
    div()
        .relative()
        .w_full()
        .h(px(PICTURE))
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(radius)
        .bg(colors.panel)
        .children(scene)
        .child(
            div()
                .absolute()
                .left(px(10.))
                .top(px(7.))
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(
                    div()
                        .font_family(look.typeface.reading_family())
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(strings::MOOD_SAMPLE.get()),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.))
                        .child(bar(34., colors.primary))
                        .child(bar(60., colors.selection)),
                ),
        )
}

impl RenderOnce for MoodTile {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Palette::load(self.look.scheme, self.look.accent);
        let active = &theme::current(cx).colors;
        let (accent, strong) = (active.accent, active.line_strong);
        let edge = if self.chosen { accent } else { colors.line };
        Button::new(self.id)
            .accessibility_label(self.name.clone())
            .selected(self.chosen)
            .flex()
            .flex_col()
            .items_start()
            .justify_start()
            .flex_1()
            .min_w_0()
            .h(px(TILE))
            .p(px(6.))
            .gap(px(6.))
            .rounded(px(Radii::of(self.look.corners).panel))
            .border_2()
            .border_color(edge)
            .focus_visible(move |style| style.border_color(strong))
            .bg(colors.bg)
            .text_color(colors.text)
            .on_click(self.on_click)
            .child(picture(&self.look, &colors))
            .child(
                div()
                    .px(px(4.))
                    .font_family(self.look.typeface.reading_family())
                    .child(self.name),
            )
    }
}
