//! Other shapes of a read mail: clean HTML for a viewer that wants HTML, and a simpler view
//! without any layout.

use std::fmt::Write as _;

use super::{Block, Document, Paragraph, PictureSource, Span, Table};

/// The same mail without layout and colors: everything one below the other.
#[must_use]
pub fn simplified(document: &Document) -> Document {
    Document {
        blocks: flat(&document.blocks),
        ..*document
    }
}

fn flat(blocks: &[Block]) -> Vec<Block> {
    let mut found = Vec::new();
    for block in blocks {
        match block {
            Block::Table(table) => {
                let cells = table.rows.iter().flatten();
                found.extend(cells.flat_map(|cell| flat(&cell.blocks)));
            }
            Block::Frame(cell) => found.extend(flat(&cell.blocks)),
            Block::Text(paragraph) => found.push(Block::Text(bare(paragraph))),
            Block::Button(button) => {
                let mut span = Span {
                    text: button.label.clone(),
                    ..Span::default()
                };
                span.marks.link = Some(button.link.clone());
                found.push(Block::Text(Paragraph {
                    spans: vec![span],
                    ..Paragraph::default()
                }));
            }
            other => found.push(other.clone()),
        }
    }
    found
}

fn bare(paragraph: &Paragraph) -> Paragraph {
    let mut bare = paragraph.clone();
    bare.align = super::Align::Left;
    for span in &mut bare.spans {
        span.marks.color = None;
        span.marks.size = None;
    }
    bare
}

/// HTML that holds only what the model holds, escaped anew.
#[must_use]
pub fn to_html(document: &Document) -> String {
    let mut html = String::new();
    write_blocks(&mut html, &document.blocks);
    html
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn write_blocks(html: &mut String, blocks: &[Block]) {
    for block in blocks {
        write_block(html, block);
    }
}

fn around(html: &mut String, tag: &str, inside: impl FnOnce(&mut String)) {
    let _ = write!(html, "<{tag}>");
    inside(html);
    let _ = write!(html, "</{tag}>");
}

fn write_block(html: &mut String, block: &Block) {
    match block {
        Block::Text(paragraph) => write_paragraph(html, paragraph),
        Block::List { ordered, items } => {
            around(html, if *ordered { "ol" } else { "ul" }, |html| {
                for item in items {
                    around(html, "li", |html| write_blocks(html, item));
                }
            });
        }
        Block::Quote(blocks) => around(html, "blockquote", |html| write_blocks(html, blocks)),
        Block::Table(table) => write_table(html, table),
        Block::Frame(cell) => around(html, "div", |html| write_blocks(html, &cell.blocks)),
        Block::Picture(picture) => write_picture(html, picture),
        Block::Button(button) => {
            let _ = write!(
                html,
                "<p><a href=\"{}\">{}</a></p>",
                escaped(&button.link),
                escaped(&button.label)
            );
        }
        Block::Rule => html.push_str("<hr>"),
    }
}

fn write_table(html: &mut String, table: &Table) {
    around(html, "table", |html| {
        for row in &table.rows {
            around(html, "tr", |html| {
                for cell in row {
                    let span = match cell.columns() {
                        1 => String::new(),
                        columns => format!(" colspan=\"{columns}\""),
                    };
                    let _ = write!(html, "<td{span}>");
                    write_blocks(html, &cell.blocks);
                    html.push_str("</td>");
                }
            });
        }
    });
}

fn write_picture(html: &mut String, picture: &super::Picture) {
    // The address is never written out, so that no viewer can ask for it.
    let source = match &picture.source {
        PictureSource::Attached(id) => format!("cid:{}", escaped(id)),
        PictureSource::Inline(_) | PictureSource::Remote(_) => "blocked:".to_owned(),
    };
    let _ = write!(
        html,
        "<img src=\"{source}\" alt=\"{}\">",
        escaped(&picture.alt)
    );
}

fn write_paragraph(html: &mut String, paragraph: &Paragraph) {
    let tag = match paragraph.heading {
        0 => "p".to_owned(),
        level => format!("h{level}"),
    };
    around(html, &tag, |html| {
        for span in &paragraph.spans {
            write_span(html, span);
        }
    });
}

fn write_span(html: &mut String, span: &Span) {
    let marks = &span.marks;
    let tags: Vec<&str> = [
        (marks.bold, "b"),
        (marks.italic, "i"),
        (marks.underline, "u"),
        (marks.strike, "s"),
    ]
    .into_iter()
    .filter_map(|(on, tag)| on.then_some(tag))
    .collect();
    if let Some(link) = &marks.link {
        let _ = write!(html, "<a href=\"{}\">", escaped(link));
    }
    for tag in &tags {
        let _ = write!(html, "<{tag}>");
    }
    html.push_str(&escaped(&span.text).replace('\n', "<br>"));
    for tag in tags.iter().rev() {
        let _ = write!(html, "</{tag}>");
    }
    if marks.link.is_some() {
        html.push_str("</a>");
    }
}
