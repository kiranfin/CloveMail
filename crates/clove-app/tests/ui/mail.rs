//! The reader draws the made up mails, in each of its shapes.

use std::{fs, path::Path, rc::Rc};

use clove_app::{
    app,
    components::{Attached, MailView},
};
use clove_core::mail_html::{self, Document, simplified};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AppContext as _, Context, ElementId, IntoElement, Modifiers, MouseButton, ParentElement as _,
    Pixels, Render, TestAppContext, VisualTestContext, Window, base::Root, div, point, px,
};

struct Page(Rc<Document>);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(MailView::new(Rc::clone(&self.0), Rc::new(Attached::new())))
    }
}

#[gpui_kit::test]
fn every_made_up_mail_is_drawn(cx: &mut TestAppContext) {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("../clove-core/tests/fixtures/mail");
    let mails: Vec<Document> = fs::read_dir(fixtures)
        .unwrap()
        .map(|file| mail_html::parse(&fs::read_to_string(file.unwrap().path()).unwrap()))
        .collect();
    assert!(mails.len() >= 10);
    cx.update(app::init);

    for mail in mails {
        for shape in [simplified(&mail), mail] {
            let (_, window) = cx.add_window_view(|window, cx| {
                let page = cx.new(|_| Page(Rc::new(shape)));
                Root::new(page, window, cx)
            });
            window.run_until_parked();
        }
    }
}

/// A window that shows one mail.
fn drawn<'a>(html: &str, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
    let mail = mail_html::parse(html);
    cx.update(app::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|_| Page(Rc::new(mail)));
        Root::new(page, window, cx)
    });
    window.run_until_parked();
    window
}

/// Where the cell of the first table stands, and how wide it is.
fn cell(window: &mut VisualTestContext, row: usize, number: usize) -> (Pixels, Pixels) {
    let id = ElementId::Name(format!("mail-cell-0-{row}-{number}").into());
    let bounds = window.update(|window, _| window.find(id).bounds());
    (bounds.origin.x, bounds.size.width)
}

#[gpui_kit::test]
fn the_cells_of_a_column_line_up_across_its_rows(cx: &mut TestAppContext) {
    let window = drawn(
        "<table><tr><td>a</td><td>A much longer second cell of the first row</td></tr>\
         <tr><td>Longer first cell</td><td>b</td></tr>\
         <tr><td colspan=2>Over both</td></tr></table>",
        cx,
    );

    assert_eq!(cell(window, 0, 0), cell(window, 1, 0));
    assert_eq!(cell(window, 0, 1), cell(window, 1, 1));
    let (first, second, both) = (cell(window, 0, 0), cell(window, 0, 1), cell(window, 2, 0));
    assert_eq!(both.0, first.0);
    assert!(
        (both.1 - (second.0 + second.1 - first.0)).abs() < px(1.),
        "{both:?}"
    );
}

#[gpui_kit::test]
fn no_cell_gets_narrower_than_its_longest_word(cx: &mut TestAppContext) {
    let word = "Donaudampfschifffahrtsgesellschaft";
    let alone = format!("<table><tr><td>{word}</td><td></td></tr></table>");
    let crowded = format!(
        "<table width=\"100%\"><tr><td width=\"5%\">{word}</td><td>{}</td></tr></table>",
        "many words that want all the room ".repeat(40)
    );

    let window = drawn(&alone, cx);
    let needed = cell(window, 0, 0).1;
    let window = drawn(&crowded, cx);

    assert!(needed > px(50.), "{needed:?}");
    assert!(
        cell(window, 0, 0).1 >= needed,
        "{:?} {needed:?}",
        cell(window, 0, 0)
    );
}

#[gpui_kit::test]
fn the_text_of_a_mail_is_told_to_a_screen_reader(cx: &mut TestAppContext) {
    let mail = mail_html::parse("<h2>Rechnung</h2><p>Bitte bis Freitag.</p>");
    cx.update(app::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|_| Page(Rc::new(mail)));
        Root::new(page, window, cx)
    });
    window.simulate_accessibility_activation();
    window.update(|window, _| window.refresh());
    window.run_until_parked();

    let tree = window.update(|window, _| window.debug_a11y_tree_json().unwrap());

    assert!(tree.contains("Rechnung"));
    assert!(tree.contains("Bitte bis Freitag."));
    assert!(tree.to_lowercase().contains("heading"));
}

#[gpui_kit::test]
fn links_lists_quotes_and_pictures_are_told_to_a_screen_reader(cx: &mut TestAppContext) {
    let mail = mail_html::parse(concat!(
        r#"<p>Siehe <a href="https://a.example/x">die <b>Seite</b></a> dazu.</p>"#,
        "<ul><li>eins</li><li>zwei</li></ul>",
        "<blockquote>Alter Satz</blockquote>",
        r#"<img src="https://a.example/p.png" alt="Ein Berg">"#,
    ));
    cx.update(app::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|_| Page(Rc::new(mail)));
        Root::new(page, window, cx)
    });
    window.simulate_accessibility_activation();
    window.update(|window, _| window.refresh());
    window.run_until_parked();

    let tree = window.update(|window, _| window.debug_a11y_tree_json().unwrap());

    // One link, although its look changes inside it.
    assert_eq!(tree.matches("\"die Seite\"").count(), 1, "{tree}");
    for told in [
        "Link",
        "a.example/x",
        "ListItem",
        "Zitat",
        "Image",
        "Ein Berg",
    ] {
        assert!(tree.contains(told), "{told} is missing: {tree}");
    }
}

#[gpui_kit::test]
fn words_are_marked_across_paragraphs_and_copied_without_opening_their_links(
    cx: &mut TestAppContext,
) {
    let mail = mail_html::from_plain("https://a.example/x\n\nzweiter Absatz");
    cx.update(app::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|_| Page(Rc::new(mail)));
        Root::new(page, window, cx)
    });
    window.run_until_parked();

    // From the start of the link to the far right of the second paragraph.
    let (from, to) = (point(px(17.), px(26.)), point(px(600.), px(54.)));
    window.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    window.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::default());
    window.simulate_mouse_up(to, MouseButton::Left, Modifiers::default());
    window.run_until_parked();
    window.simulate_keystrokes("ctrl-c");

    let copied = window.read_from_clipboard().and_then(|item| item.text());
    let copied = copied.unwrap_or_default();
    assert!(copied.contains("a.example/x"), "{copied:?}");
    assert!(copied.contains("zweiter Absatz"), "{copied:?}");
    assert_eq!(window.opened_url(), None);
}

#[gpui_kit::test]
fn a_click_on_a_button_of_a_mail_opens_its_address(cx: &mut TestAppContext) {
    let mail = mail_html::parse(r#"<a href="https://a.example/x" style="background:#000">Go</a>"#);
    cx.update(app::init);
    let (_, window) = cx.add_window_view(|window, cx| {
        let page = cx.new(|_| Page(Rc::new(mail)));
        Root::new(page, window, cx)
    });
    window.run_until_parked();

    window.update(|window, cx| window.click(("mail-button", 1_usize), cx));
    window.run_until_parked();

    assert_eq!(window.opened_url().as_deref(), Some("https://a.example/x"));
}

#[gpui_kit::test]
fn a_link_in_centered_or_right_aligned_text_is_hit_where_it_is_drawn(cx: &mut TestAppContext) {
    cx.update(app::init);
    for (align, share) in [("center", 0.5), ("right", 1.0)] {
        let html =
            format!(r#"<p align="{align}"><a href="https://a.example/{align}">Go on</a></p>"#);
        let (_, window) = cx.add_window_view(|window, cx| {
            let page = cx.new(|_| Page(Rc::new(mail_html::parse(&html))));
            Root::new(page, window, cx)
        });
        window.run_until_parked();

        // Inside the padding of the paper, on the first line, where the words stand.
        let room = window.update(|window, _| window.viewport_size().width) - px(32.);
        let x = px(16.) + (room - px(20.)) * share + px(10.) * (1. - share);
        window.simulate_click(point(x, px(26.)), Modifiers::default());

        let expected = format!("https://a.example/{align}");
        assert_eq!(window.opened_url(), Some(expected));
    }
}
