//! The line that changes the look and the page of the showcase.

use crate::{
    components::{Choice, Segmented},
    strings,
};
use clove_core::{ColorScheme, Corners, IconStyle, LanguageChoice, Mood, Settings, Typeface};
use gpui_kit::{
    AnyElement, Context, IntoElement as _, ParentElement as _, Styled as _, WeakEntity, Window,
    div, px,
};

use super::{Page, Showcase, t};

pub struct Switches {
    mood: Choice<Option<Mood>>,
    scheme: Choice<ColorScheme>,
}

impl Switches {
    pub fn new(settings: &Settings, window: &mut Window, cx: &mut Context<Showcase>) -> Self {
        let look = settings.appearance;
        let mut moods: Vec<_> = Mood::ALL
            .map(|mood| (Some(mood), strings::mood(mood).get()))
            .into();
        // A look that matches no mood gets a name, so that the field is never empty.
        if Mood::of(&look).is_none() {
            moods.push((None, t("Eigene", "Custom")));
        }
        let schemes = ColorScheme::ALL.map(|s| (s, strings::scheme(s).get()));
        let mood = Choice::new(
            &moods,
            &Mood::of(&look),
            |this: &mut Showcase, mood, window, cx| {
                if let Some(mood) = mood {
                    this.settings.appearance = mood.appearance();
                    this.rebuild_switches(window, cx);
                }
            },
            window,
            cx,
        );
        let scheme = Choice::new(
            &schemes,
            &look.scheme,
            |this: &mut Showcase, scheme, window, cx| {
                this.settings.appearance.scheme = scheme;
                this.rebuild_switches(window, cx);
            },
            window,
            cx,
        );
        Self { mood, scheme }
    }
}

/// Changes one setting of the showcase, which is not saved anywhere.
fn change<T: Copy + 'static>(
    view: &WeakEntity<Showcase>,
    set: impl Fn(&mut Showcase, T) + 'static,
) -> impl Fn(T, &mut Window, &mut gpui_kit::App) + 'static {
    let view = view.clone();
    move |value, window, cx| {
        // The showcase is closing if it is gone.
        let _ = view.update(cx, |this, cx| {
            set(this, value);
            this.rebuild_switches(window, cx);
        });
    }
}

impl Showcase {
    fn rebuild_switches(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Self::follow(&self.settings, self.system_language, cx);
        self.switches = Switches::new(&self.settings, window, cx);
    }

    pub(super) fn switch_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity().downgrade();
        let line = div()
            .flex()
            .flex_wrap()
            .flex_shrink_0()
            .items_center()
            .gap(px(8.))
            .px(px(12.))
            .pb(px(10.));
        line.child(self.page_switch(&view))
            .child(self.switches.mood.element("mood", t("Stimmung", "Mood")))
            .child(
                self.switches
                    .scheme
                    .element("scheme", t("Farbschema", "Color scheme")),
            )
            .child(self.icon_switch(&view))
            .child(self.corner_switch(&view))
            .child(self.typeface_switch(&view))
            .child(self.language_switch(&view))
            .into_any_element()
    }

    fn page_switch(&self, view: &WeakEntity<Self>) -> Segmented<Page> {
        let pages = [
            (Page::Controls, t("Knöpfe", "Buttons")),
            (Page::Forms, t("Formular", "Form")),
            (Page::Lists, t("Listen", "Lists")),
            (Page::Messages, t("Meldungen", "Messages")),
            (Page::Looks, t("Aussehen", "Look")),
            (Page::Motion, t("Bewegung", "Motion")),
        ];
        let pick = change(view, |this, page| this.page = page);
        Segmented::new("page", &pages, self.page, pick)
    }

    fn icon_switch(&self, view: &WeakEntity<Self>) -> Segmented<IconStyle> {
        let styles = [
            (IconStyle::Line, t("Linie", "Line")),
            (IconStyle::Duo, t("Zweifarbig", "Duotone")),
            (IconStyle::Full, t("Gefüllt", "Filled")),
        ];
        let pick = change(view, |this, icons| this.settings.appearance.icons = icons);
        Segmented::new("icons", &styles, self.settings.appearance.icons, pick)
    }

    fn corner_switch(&self, view: &WeakEntity<Self>) -> Segmented<Corners> {
        let corners = [
            (Corners::Eckig, t("Eckig", "Square")),
            (Corners::Weich, t("Weich", "Soft")),
            (Corners::Rund, t("Rund", "Round")),
        ];
        let pick = change(view, |this, corners| {
            this.settings.appearance.corners = corners;
        });
        Segmented::new("corners", &corners, self.settings.appearance.corners, pick)
    }

    fn typeface_switch(&self, view: &WeakEntity<Self>) -> Segmented<Typeface> {
        let typefaces = [
            (Typeface::Klar, t("Klar", "Clear")),
            (Typeface::Weich, t("Weich", "Soft")),
            (Typeface::Buch, t("Buch", "Book")),
        ];
        let pick = change(view, |this, typeface| {
            this.settings.appearance.typeface = typeface;
        });
        let chosen = self.settings.appearance.typeface;
        Segmented::new("typeface", &typefaces, chosen, pick)
    }

    fn language_switch(&self, view: &WeakEntity<Self>) -> Segmented<LanguageChoice> {
        let languages = [
            (LanguageChoice::German, "DE"),
            (LanguageChoice::English, "EN"),
        ];
        let pick = change(view, |this, language| this.settings.language = language);
        Segmented::new("language", &languages, self.settings.language, pick)
    }
}
