//! The page with its moods on top and one line for each value below.

use clove_core::{Accent, Appearance, ColorScheme, Corners, IconStyle, Mood, Scene, Typeface};
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Window, base::TestSupportExt as _, div, img, px,
};

use super::{DesignAsk, DesignPage};
use crate::{
    components::{
        ActionButton, ButtonKind, ColorDot, MoodTile, Scrolled, Segmented, look_row, said,
    },
    strings::{self, Text},
    theme::{self, Palette, opaque},
};

/// Moods in one row.
const PER_ROW: usize = 3;

/// A filled shape as the picture of a dot.
fn fill(color: gpui_kit::Rgba, radius: f32, cx: &App) -> AnyElement {
    div()
        .size_full()
        .rounded(px(radius))
        .border_1()
        .border_color(theme::current(cx).colors.line_strong)
        .bg(color)
        .into_any_element()
}

impl DesignPage {
    fn header(&self, look: Appearance, cx: &mut Context<Self>) -> Div {
        let mix = Mood::of(&look).is_none() && self.own != Some(look);
        let note = if mix {
            format!(
                "{} {}",
                strings::MIX_UNSAVED.get(),
                strings::DESIGN_NOTE.get()
            )
        } else {
            strings::DESIGN_NOTE.get().to_owned()
        };
        let muted = theme::current(cx).colors.muted;
        let back = cx.listener(|this: &mut Self, _, _, cx| this.pick(this.before, cx));
        let back = ActionButton::new(
            "design-back",
            strings::DESIGN_BACK.get(),
            ButtonKind::Secondary,
        )
        .enabled(look != self.before)
        .on_click(back);
        let save = cx.listener(move |_, _, _, cx| cx.emit(DesignAsk::SaveOwn(look)));
        let save = ActionButton::new(
            "design-save",
            strings::SAVE_MOOD.get(),
            ButtonKind::Secondary,
        )
        .enabled(mix)
        .on_click(save);
        let title = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                said(strings::DESIGN.get())
                    .text_size(px(24.))
                    .line_height(px(30.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(said(note).text_color(muted));
        div()
            .flex_shrink_0()
            .px(px(28.))
            .pt(px(24.))
            .pb(px(14.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(title)
            .child(back)
            .child(save)
    }

    /// The six moods, and the own one once it was saved.
    fn moods(&self, look: Appearance, cx: &mut Context<Self>) -> Div {
        let built_in = Mood::ALL.map(|mood| (strings::mood(mood), mood.appearance()));
        let own = self.own.map(|own| (strings::OWN_MOOD, own));
        let moods: Vec<(Text, Appearance)> = built_in.into_iter().chain(own).collect();
        let mut tiles = moods.into_iter().enumerate().map(|(index, (name, mood))| {
            let pick = cx.listener(move |this: &mut Self, _, _, cx| this.pick(mood, cx));
            MoodTile::new(("mood", index), name.get(), mood, mood == look, pick)
        });
        let mut grid = div().flex().flex_col().gap(px(12.)).pb(px(16.));
        loop {
            let row: Vec<_> = tiles.by_ref().take(PER_ROW).collect();
            if row.is_empty() {
                return grid;
            }
            // Empty places keep the tiles of a short row as wide as the others.
            let empty = (row.len()..PER_ROW).map(|_| div().flex_1());
            grid = grid.child(div().flex().gap(px(12.)).children(row).children(empty));
        }
    }

    fn schemes(look: Appearance, cx: &mut Context<Self>) -> AnyElement {
        let radius = theme::current(cx).radii.control;
        let dots = ColorScheme::ALL
            .into_iter()
            .enumerate()
            .map(|(index, scheme)| {
                let surface = Palette::load(scheme, look.accent).panel;
                let changed = Appearance { scheme, ..look };
                let pick = cx.listener(move |this: &mut Self, _, _, cx| this.pick(changed, cx));
                ColorDot::new(
                    ("scheme-dot", index),
                    strings::scheme(scheme).get(),
                    fill(surface, radius, cx),
                    look.scheme == scheme,
                    pick,
                )
            });
        let dots: Vec<_> = dots.collect();
        div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(dots)
            .into_any_element()
    }

    fn accents(&self, look: Appearance, cx: &mut Context<Self>) -> AnyElement {
        let built_in = Accent::BUILT_IN.into_iter().enumerate();
        let dots = built_in.map(|(index, accent)| {
            let color = Palette::load(look.scheme, accent).primary;
            let changed = Appearance { accent, ..look };
            let pick = cx.listener(move |this: &mut Self, _, _, cx| this.pick(changed, cx));
            let name = strings::accent(accent).get();
            let chosen = look.accent == accent;
            ColorDot::new(
                ("accent-dot", index),
                name,
                fill(color, 32., cx),
                chosen,
                pick,
            )
            .round()
        });
        let dots: Vec<_> = dots.collect();
        let custom = matches!(look.accent, Accent::Custom(_));
        let open = cx.listener(|this: &mut Self, _, window, cx| this.toggle_wheel(window, cx));
        let wheel = img("images/color-wheel.png").size_full().into_any_element();
        let wheel = ColorDot::new(
            "accent-own",
            strings::accent(Accent::Custom(opaque(theme::current(cx).colors.primary))).get(),
            wheel,
            custom || self.wheel.is_some(),
            open,
        )
        .round();
        let unfolded = self
            .wheel
            .as_ref()
            .map(|(wheel, _)| div().pt(px(10.)).child(wheel.clone()));
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(dots)
                    .child(wheel),
            )
            .children(unfolded)
            .children(Self::moved_note(look, cx))
            .into_any_element()
    }

    /// Says so where outlines and dots are lighter or darker than the chosen color.
    fn moved_note(look: Appearance, cx: &App) -> Option<impl IntoElement + use<>> {
        let Accent::Custom(chosen) = look.accent else {
            return None;
        };
        let colors = &theme::current(cx).colors;
        let shown = opaque(colors.accent);
        (shown != chosen).then(|| {
            let note = format!("{} {}.", strings::ACCENT_MOVED.get(), shown.text());
            div()
                .id("accent-moved")
                .test_support()
                .pt(px(8.))
                .text_size(px(12.))
                .text_color(colors.muted)
                .child(said(note))
        })
    }

    /// One line whose values are words.
    fn words<T: Copy + PartialEq + 'static>(
        id: &'static str,
        options: impl IntoIterator<Item = (T, Text)>,
        chosen: T,
        set: fn(&mut Appearance, T),
        look: Appearance,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let options: Vec<_> = options
            .into_iter()
            .map(|(value, name)| (value, name.get()))
            .collect();
        let page = cx.entity().downgrade();
        let pick = move |value, _: &mut Window, cx: &mut App| {
            let mut changed = look;
            set(&mut changed, value);
            // The window is closing if the page is gone.
            let _ = page.update(cx, |this, cx| this.pick(changed, cx));
        };
        div()
            .flex()
            .child(Segmented::new(id, &options, chosen, pick))
            .into_any_element()
    }

    fn lines(&self, look: Appearance, cx: &mut Context<Self>) -> Vec<Div> {
        let typeface = Self::words(
            "look-typeface",
            Typeface::ALL.into_iter().zip(strings::TYPEFACES),
            look.typeface,
            |look, value| look.typeface = value,
            look,
            cx,
        );
        let icons = Self::words(
            "look-icons",
            IconStyle::ALL.into_iter().zip(strings::ICON_STYLES),
            look.icons,
            |look, value| look.icons = value,
            look,
            cx,
        );
        let corners = Self::words(
            "look-corners",
            Corners::ALL.into_iter().zip(strings::CORNER_STYLES),
            look.corners,
            |look, value| look.corners = value,
            look,
            cx,
        );
        let scenes = [
            Scene::Off,
            Scene::See,
            Scene::Wald,
            Scene::Huegel,
            Scene::Stadt,
        ];
        let scene = Self::words(
            "look-scene",
            scenes.into_iter().zip(strings::SCENES),
            look.scene,
            |look, value| look.scene = value,
            look,
            cx,
        );
        let schemes = Self::schemes(look, cx);
        let accents = self.accents(look, cx);
        [
            (strings::SCHEME, schemes),
            (strings::LOOK_ACCENT, accents),
            (strings::LOOK_TYPEFACE, typeface),
            (strings::LOOK_ICONS, icons),
            (strings::LOOK_CORNERS, corners),
            (strings::LOOK_SCENE, scene),
        ]
        .map(|(label, control)| look_row(label.get(), control, cx))
        .into()
    }
}

impl Render for DesignPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let look = theme::current(cx).appearance;
        let header = self.header(look, cx);
        let column = div()
            .flex()
            .flex_col()
            .px(px(28.))
            .pb(px(16.))
            .child(self.moods(look, cx))
            .children(self.lines(look, cx));
        let theme = theme::current(cx);
        div()
            .id("design-page")
            .test_support()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(px(theme.radii.panel))
            .bg(theme.colors.panel)
            .child(header)
            .child(Scrolled::column("design-scroll", column).flex_1().min_h_0())
    }
}
