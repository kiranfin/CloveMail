//! Trial A: newsletters without a web view, three ways side by side.
//! `cargo run -p clove-app --example trial_html -- <folder with .html or .eml files>`
//! Without a folder it shows the made up fixtures. Nothing is fetched and nothing is logged.
//! `CLOVE_TRIAL_SCHEME` picks the color scheme, for example `Graphit`.

mod load;

use std::{path::PathBuf, rc::Rc, sync::Arc, time::Instant};

use clove_app::{
    app, assets,
    components::{MailView, NavEntry, Scrolled, Segmented, SmoothScroll, icon, title_bar},
    theme,
};
use clove_core::{
    Appearance, ColorScheme,
    mail_html::{simplified, to_html},
};
use gpui_kit::{
    AnyElement, AppContext as _, Context, Image, ImageSource, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Styled as _, TitlebarOptions, Window, WindowOptions,
    base::text::TextView, div, px,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Variant {
    /// The text view of GPUI Kit.
    Kit,
    /// Our own renderer.
    Own,
    /// Text without layout.
    Simple,
}

struct Trial {
    mails: Vec<load::Mail>,
    shown: usize,
    variant: Variant,
    /// When the last change was asked for, until the frame after it is there.
    asked: Option<Instant>,
    drawn_in: Option<f64>,
}

impl Trial {
    fn change(&mut self, change: impl FnOnce(&mut Self), cx: &mut Context<Self>) {
        change(self);
        self.asked = Some(Instant::now());
        self.drawn_in = None;
        cx.notify();
    }

    fn files(&self, cx: &mut Context<Self>) -> AnyElement {
        let c = theme::current(cx).colors.clone();
        let entries: Vec<_> = self
            .mails
            .iter()
            .enumerate()
            .map(|(at, mail)| {
                let this = cx.entity();
                let pick = move |_: &_, _: &mut Window, cx: &mut gpui_kit::App| {
                    this.update(cx, |trial, cx| trial.change(|t| t.shown = at, cx));
                };
                NavEntry::new(
                    ("mail", at),
                    icon("inbox", c.muted),
                    mail.name.clone(),
                    pick,
                )
                .current(at == self.shown)
            })
            .collect();
        let list = div()
            .flex()
            .flex_col()
            .gap(px(2.))
            .pr(px(10.))
            .children(entries);
        Scrolled::column("files", list)
            .w(px(240.))
            .flex_shrink_0()
            .into_any_element()
    }

    fn facts(&self) -> SharedString {
        let mail = &self.mails[self.shown];
        let drawn = self
            .drawn_in
            .map_or("...".to_owned(), |ms| format!("{ms:.0} ms"));
        format!(
            "{} KB, read in {:.1} ms, drawn after {drawn}, {} remote pictures blocked{}",
            mail.size / 1024,
            mail.parsed_in,
            mail.read.remote_pictures,
            if mail.read.complete { "" } else { ", cut off" },
        )
        .into()
    }

    fn bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let variants = Segmented::new(
            "variant",
            &[
                (Variant::Kit, "A: GPUI Kit"),
                (Variant::Own, "B: eigener Renderer"),
                (Variant::Simple, "C: vereinfacht"),
            ],
            self.variant,
            move |variant, _, cx| {
                this.update(cx, |trial, cx| trial.change(|t| t.variant = variant, cx));
            },
        );
        let muted = theme::current(cx).colors.muted;
        div()
            .flex()
            .items_center()
            .gap(px(16.))
            .child(variants)
            .child(div().text_color(muted).child(self.facts()))
            .into_any_element()
    }

    fn mail(&self) -> AnyElement {
        let mail = &self.mails[self.shown];
        let read = Rc::clone(&mail.read);
        let attached = Rc::clone(&mail.attached);
        match self.variant {
            Variant::Own => MailView::new(read, attached).into_any_element(),
            Variant::Simple => {
                MailView::new(Rc::new(simplified(&read)), attached).into_any_element()
            }
            Variant::Kit => {
                let pictures = (*attached).clone();
                TextView::html(("kit", self.shown), to_html(&read))
                    .image_source(move |uri| {
                        // Never anything but what the mail brought along.
                        let found = uri.strip_prefix("cid:").and_then(|id| pictures.get(id));
                        let none = || Arc::new(Image::empty());
                        ImageSource::Image(found.cloned().unwrap_or_else(none))
                    })
                    .on_link_click(|url, _, _, cx| cx.open_url(url))
                    .into_any_element()
            }
        }
    }
}

impl Render for Trial {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(asked) = self.asked.take() {
            let this = cx.entity();
            window.on_next_frame(move |_, cx| {
                this.update(cx, |trial, cx| {
                    trial.drawn_in = Some(asked.elapsed().as_secs_f64() * 1000.);
                    cx.notify();
                });
            });
        }
        let files = self.files(cx);
        let bar = self.bar(cx);
        // A key of its own, so that every mail starts at its top.
        let key = self.shown * 3 + self.variant as usize;
        let page = Scrolled::column(("page", key), div().pr(px(12.)).child(self.mail()));
        let theme = theme::current(cx);
        let c = &theme.colors;
        let right = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(bar)
            .child(page.flex_1().min_h_0());
        let content = div()
            .id("trial")
            .size_full()
            .flex()
            .flex_col()
            .bg(c.bg)
            .text_color(c.text)
            .text_size(px(13.))
            .line_height(px(19.))
            .font_family(theme.appearance.typeface.interface_family())
            .child(title_bar(Vec::new(), None, cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap(px(12.))
                    .p(px(12.))
                    .child(files)
                    .child(right),
            );
        SmoothScroll::new(content)
    }
}

fn folder() -> PathBuf {
    std::env::args_os().nth(1).map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../clove-core/tests/fixtures/mail"),
        PathBuf::from,
    )
}

/// The scheme named in `CLOVE_TRIAL_SCHEME`, to look at the mails in another one.
fn chosen_scheme() -> Option<ColorScheme> {
    let named = std::env::var("CLOVE_TRIAL_SCHEME").ok()?;
    ColorScheme::ALL
        .into_iter()
        .find(|scheme| format!("{scheme:?}").eq_ignore_ascii_case(&named))
}

fn main() {
    gpui_kit::application()
        .with_assets(assets::Assets)
        .run(|cx| {
            app::init(cx);
            if let Some(scheme) = chosen_scheme() {
                theme::apply(
                    Appearance {
                        scheme,
                        ..Appearance::default()
                    },
                    cx,
                );
            }
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Clove Mail Trial A".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..WindowOptions::default()
            };
            gpui_kit::open_window(options, cx, |_, cx| {
                cx.on_window_closed(|cx, _| cx.quit()).detach();
                cx.new(|_| Trial {
                    mails: load::mails(&folder()),
                    shown: 0,
                    variant: Variant::Own,
                    asked: Some(Instant::now()),
                    drawn_in: None,
                })
            })
            .detach();
            cx.activate(true);
        });
}
