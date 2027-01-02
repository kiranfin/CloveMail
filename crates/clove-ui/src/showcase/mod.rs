//! Every component in every state, with a switch for scheme, mood, look and language. The
//! PC opens it with `cargo run -p clove-app --example showcase`, the phone as its test app.

mod controls;
mod forms;
mod lists;
mod looks;
mod messages;
mod motion;
mod switches;
mod writing;

use clove_core::{Settings, UiLanguage};
use gpui_kit::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Window, div, px,
};

use crate::{
    components::{Scrolled, SmoothScroll, title_bar},
    strings, theme,
};

/// The pages, each small enough for one screenshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Controls,
    Forms,
    Lists,
    Messages,
    Looks,
    Motion,
}

/// The view of the showcase. What it changes is not saved.
pub struct Showcase {
    settings: Settings,
    system_language: UiLanguage,
    page: Page,
    switches: switches::Switches,
    forms: forms::State,
    lists: lists::State,
    messages: messages::State,
    writing: writing::State,
    /// How often the motion was played.
    round: u64,
}

/// A text of the showcase itself, in the spoken language.
fn t(german: &'static str, english: &'static str) -> &'static str {
    strings::Text::new(german, english).get()
}

/// A titled block of samples.
fn block(title: &'static str, rows: Vec<AnyElement>, cx: &gpui_kit::App) -> AnyElement {
    let theme = theme::current(cx);
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(14.))
        .rounded(px(theme.radii.panel))
        .bg(theme.colors.panel)
        .child(div().text_color(theme.colors.muted).child(title))
        .children(rows)
        .into_any_element()
}

/// Samples side by side.
fn row(items: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .children(items)
        .into_any_element()
}

/// Two columns of blocks.
fn columns(left: Vec<AnyElement>, right: Vec<AnyElement>) -> AnyElement {
    let column = |side: &'static str, blocks: Vec<AnyElement>| {
        // Narrower than two of these, as on a phone, they stand below each other.
        let column = div()
            .flex_1()
            .min_w(px(300.))
            .flex()
            .flex_col()
            .gap(px(12.));
        column.debug_selector(|| side.into()).children(blocks)
    };
    div()
        .flex()
        .flex_wrap()
        .items_start()
        .gap(px(12.))
        .child(column("column-left", left))
        .child(column("column-right", right))
        .into_any_element()
}

impl Showcase {
    /// Starts with the look and the language of `settings`.
    pub fn new(
        settings: Settings,
        system_language: UiLanguage,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::follow(&settings, system_language, cx);
        Self {
            page: Page::Controls,
            system_language,
            switches: switches::Switches::new(&settings, window, cx),
            forms: forms::State::new(window, cx),
            lists: lists::State::new(cx),
            messages: messages::State::new(cx),
            writing: writing::State::new(window, cx),
            round: 0,
            settings,
        }
    }

    fn follow(settings: &Settings, system_language: UiLanguage, cx: &mut Context<Self>) {
        strings::speak(settings.language.language(system_language));
        cx.set_global(strings::Spoken);
        theme::apply(settings.appearance, cx);
        cx.notify();
    }

    fn page(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        match self.page {
            Page::Controls => controls::page(cx),
            Page::Forms => self.forms_page(window, cx),
            Page::Lists => self.lists_page(cx),
            Page::Messages => messages::page(cx),
            Page::Looks => looks::page(cx),
            Page::Motion => self.motion_page(window, cx),
        }
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A phone has no window to move or close, it has system bars to stay clear of.
        let bar = (!cfg!(target_os = "android")).then(|| title_bar(Vec::new(), None, cx));
        let insets = window.insets();
        let switches = self.switch_bar(cx);
        let page = self.page(window, cx);
        let overlays = self.overlays(cx);
        let theme = theme::current(cx);
        let c = &theme.colors;
        let body = Scrolled::column("showcase-body", div().px(px(12.)).pb(px(12.)).child(page));
        let name: SharedString = "showcase".into();
        let content = div()
            .id(name)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .pt(insets.safe_area.top)
            .pl(insets.safe_area.left)
            .pr(insets.safe_area.right)
            .pb(insets.safe_area.bottom.max(insets.ime.bottom))
            .bg(c.bg)
            .text_color(c.text)
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(theme.appearance.typeface.interface_family())
            .children(bar)
            .child(switches)
            .child(body.flex_1().min_h_0())
            .children(overlays);
        SmoothScroll::new(content)
    }
}
