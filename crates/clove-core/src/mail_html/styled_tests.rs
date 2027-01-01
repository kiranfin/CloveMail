//! Style sheets, and the looks of boxes and tables that come from them.

use std::time::{Duration, Instant};

use super::*;
use crate::AccentColor;

fn color_of(mail: &Document) -> Option<String> {
    let paragraphs = mail.paragraphs();
    let span = paragraphs.first()?.spans.first()?;
    span.marks.color.map(AccentColor::text)
}

#[test]
fn the_stronger_selector_wins_and_the_inline_style_over_all() {
    let sheet = "<style>p#x { color: #030303 } div p { color: #020202 } \
                 p { color: #010101 } .a { color: #040404 }</style>";
    let color = |body: &str| color_of(&parse(&format!("{sheet}{body}")));

    assert_eq!(color("<p>w</p>").as_deref(), Some("#010101"));
    assert_eq!(color("<div><p>w</p></div>").as_deref(), Some("#020202"));
    assert_eq!(color("<p class=a>w</p>").as_deref(), Some("#040404"));
    assert_eq!(color("<p class=a id=x>w</p>").as_deref(), Some("#030303"));
    let inline = "<p id=x style=\"color:#050505\">w</p>";
    assert_eq!(color(inline).as_deref(), Some("#050505"));
}

#[test]
fn what_is_not_understood_is_left_out() {
    let sheet = "<style>@media (max-width: 1px) { p { color: #010101 } } \
                 p:hover, p > b, p[lang] { color: #020202 }</style>\
                 <style media=print>p { color: #030303 }</style>";

    let mail = parse(&format!("{sheet}<p>w</p>"));

    assert_eq!(color_of(&mail), None);
    assert!(mail.complete);
}

#[test]
fn a_class_can_hide_and_a_class_of_a_link_makes_it_a_button() {
    let mail = parse(
        "<style>.gone { display: none } a.go { background-color: #123456 }</style>\
         <div class=gone>unseen</div><a class=go href=\"https://a.example\">Go</a>",
    );

    assert!(
        matches!(mail.blocks.as_slice(), [Block::Button(_)]),
        "{:?}",
        mail.blocks
    );
    assert_eq!(mail.text(), "Go\n");
}

#[test]
fn hidden_rows_and_cells_take_no_column() {
    let mail = parse(
        "<style>.gone { display: none }</style><table><tr><td>a</td><td class=gone>x</td>\
         <td>b</td></tr><tr class=gone><td>y</td><td>z</td></tr></table>",
    );

    let [Block::Table(table)] = mail.blocks.as_slice() else {
        panic!("{:?}", mail.blocks);
    };
    assert_eq!(table.rows.len(), 1);
    assert_eq!(table.rows[0].len(), 2);
}

#[test]
fn boxes_and_cells_keep_what_the_mail_says_about_them() {
    let mail = parse(
        "<table cellpadding=6 cellspacing=0 style=\"max-width:500px;margin:0 auto;\
         border:1px solid #cccccc;border-radius:8px\"><tr valign=top>\
         <td colspan=2 style=\"padding:1px 2px 3px\">a</td></tr>\
         <tr><td>b</td><td width=\"30%\">c</td></tr></table>",
    );

    let [Block::Table(table)] = mail.blocks.as_slice() else {
        panic!("{:?}", mail.blocks);
    };
    let frame = table.frame;
    assert_eq!(
        (frame.max_width, frame.radius, table.spacing),
        (Some(500), 8, 0)
    );
    assert_eq!((frame.border, frame.place), (Sides::all(1), Align::Center));
    let first = &table.rows[0][0];
    assert_eq!((first.columns(), first.frame.valign), (2, VAlign::Top));
    let padding = first.frame.padding;
    assert_eq!(
        (padding.top, padding.right, padding.bottom, padding.left),
        (1, 2, 3, 2)
    );
    assert_eq!(table.rows[1][0].frame.padding, Sides::all(6));
    assert_eq!(table.rows[1][1].frame.width, Some(Width::Percent(30)));
}

#[test]
fn a_table_of_one_cell_without_a_width_is_as_wide_as_what_is_in_it() {
    let mail = parse(
        "<center><table><tr><td bgcolor=\"#e8590c\" style=\"padding:14px\">Shop</td></tr>\
         </table></center>",
    );

    let [Block::Frame(cell)] = mail.blocks.as_slice() else {
        panic!("{:?}", mail.blocks);
    };
    assert_eq!((cell.frame.fit, cell.frame.place), (true, Align::Center));
}

#[test]
fn the_made_up_notification_and_the_mail_of_classes_are_read_in_order() {
    let workflow = parse(include_str!("../../tests/fixtures/mail/11-workflow.html"));
    let classes = parse(include_str!("../../tests/fixtures/mail/12-classes.html"));

    assert!(workflow.complete && classes.complete);
    let text = workflow.text();
    let order = [
        "Build failed",
        "Open the run",
        "build-windows",
        "dependencies",
        "formatting",
        "Manage your notifications",
    ];
    let places: Vec<_> = order.map(|words| text.find(words)).into();
    assert!(
        places.iter().all(Option::is_some) && places.is_sorted(),
        "{text}"
    );
    assert!(!classes.text().contains("nobody should see"));
    assert!(classes.text().contains("Renew all"));
}

#[test]
fn a_centering_cell_does_not_center_the_words_of_a_table_inside() {
    let table = "<table><tr><td>w</td></tr></table>";
    let align = |outer: &str| {
        let mail = parse(&format!("<div {outer}>{table}</div>"));
        mail.paragraphs()[0].align
    };

    assert_eq!(align("align=center"), Align::Left);
    assert_eq!(align("style=\"text-align:center\""), Align::Center);
}

#[test]
fn old_borders_thin_rows_and_points_are_read() {
    let mail = parse(
        "<table border=1><tr><td style=\"font-size:12.0pt\">a</td><td>b</td></tr>\
         <tr><td height=1 colspan=2 bgcolor=#dddddd>&nbsp;</td></tr></table>",
    );

    let [Block::Table(table)] = mail.blocks.as_slice() else {
        panic!("{:?}", mail.blocks);
    };
    assert_eq!(table.frame.border, Sides::all(1));
    assert_eq!(table.rows[0][1].frame.border, Sides::all(1));
    assert_eq!(table.rows[1][0].blocks, [Block::Rule]);
    assert_eq!(mail.paragraphs()[0].spans[0].marks.size, Some(16));
}

#[test]
fn a_hostile_sheet_ends_in_time() {
    let many = ".a .a .a .a .a .a .a .b { color: red } ".repeat(10_000);
    let body = format!(
        "{}{}",
        "<div class=a>".repeat(150),
        "<p class=b>w</p>".repeat(9000)
    );
    let huge = format!("<style>{}</style>", "x { y: z } ".repeat(100_000));
    let open = "<style>{{{{ /* \"".repeat(5000);

    for html in [
        format!("<style>{many}</style>{body}"),
        huge + "<p>w</p>",
        open,
    ] {
        let started = Instant::now();
        let _ = parse(&html);
        assert!(
            started.elapsed() < Duration::from_secs(8),
            "{:?}",
            started.elapsed()
        );
    }
}
