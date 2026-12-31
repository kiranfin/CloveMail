//! Every component in every state, with a switch for scheme, mood, look and language.
//! `cargo run -p clove-app --example showcase`

mod controls;
mod forms;
mod lists;
mod looks;
mod messages;
mod motion;
mod switches;
mod writing;

use clove_app::{
    app, assets,
    components::{SmoothScroll, title_bar},
    data::{SETTINGS, data_folder},
    strings, theme,
};
use clove_core::{Settings, Store};
use gpui_kit::{
    AnyElement, AppContext as _, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, TitlebarOptions, Window, WindowOptions, div, px,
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

struct Showcase {
    settings: Settings,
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
    let column = |blocks: Vec<AnyElement>| {
        let column = div().flex_1().min_w_0().flex().flex_col().gap(px(12.));
        column.children(blocks)
    };
    div()
        .flex()
        .items_start()
        .gap(px(12.))
        .child(column(left))
        .child(column(right))
        .into_any_element()
}

impl Showcase {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Store::new(data_folder());
        let settings: Settings = store.load(SETTINGS).unwrap_or_default();
        Self::follow(&settings, cx);
        Self {
            page: Page::Controls,
            switches: switches::Switches::new(&settings, window, cx),
            forms: forms::State::new(window, cx),
            lists: lists::State::new(cx),
            messages: messages::State::new(cx),
            writing: writing::State::new(window, cx),
            round: 0,
            settings,
        }
    }

    fn follow(settings: &Settings, cx: &mut Context<Self>) {
        strings::speak(settings.language.language(app::system_language()));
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
        let bar = title_bar(Vec::new(), None, cx);
        let switches = self.switch_bar(cx);
        let page = self.page(window, cx);
        let overlays = self.overlays(cx);
        let theme = theme::current(cx);
        let c = &theme.colors;
        let body = clove_app::components::Scrolled::column(
            "showcase-body",
            div().px(px(12.)).pb(px(12.)).child(page),
        );
        let name: SharedString = "showcase".into();
        let content = div()
            .id(name)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c.bg)
            .text_color(c.text)
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(theme.appearance.typeface.interface_family())
            .child(bar)
            .child(switches)
            .child(body.flex_1().min_h_0())
            .children(overlays);
        SmoothScroll::new(content)
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            app::init(cx);
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Clove Mail Showcase".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..WindowOptions::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.on_window_closed(|cx, _| cx.quit()).detach();
                cx.new(|cx| Showcase::new(window, cx))
            })
            .detach();
            cx.activate(true);
        });
}
