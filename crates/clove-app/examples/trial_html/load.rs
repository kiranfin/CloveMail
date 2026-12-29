//! The mails of the trial: `.html` and `.eml` files of one folder, and two large ones that
//! are made here.

use std::{collections::HashMap, fs, path::Path, rc::Rc, time::Instant};

use clove_app::components::{Attached, picture_of};
use clove_core::mail_html::{self, Document};
use mail_parser::MessageParser;

/// A mail that is ready to be drawn.
pub struct Mail {
    pub name: String,
    pub read: Rc<Document>,
    pub attached: Rc<Attached>,
    /// The size of its HTML in bytes.
    pub size: usize,
    /// How long reading it took, in milliseconds.
    pub parsed_in: f64,
}

impl Mail {
    fn new(name: String, html: &str, attached: Attached) -> Self {
        let start = Instant::now();
        let read = mail_html::parse(html);
        Self {
            name,
            parsed_in: start.elapsed().as_secs_f64() * 1000.,
            read: Rc::new(read),
            attached: Rc::new(attached),
            size: html.len(),
        }
    }
}

fn from_eml(name: String, bytes: &[u8]) -> Option<Mail> {
    let message = MessageParser::default().parse(bytes)?;
    let html = message.body_html(0)?;
    let attached: Attached = message
        .attachments()
        .filter_map(|part| {
            let id = part.content_id()?.trim_matches(['<', '>']).to_owned();
            Some((id, picture_of(&part.decoded())?))
        })
        .collect::<HashMap<_, _>>();
    Some(Mail::new(name, &html, attached))
}

fn from_file(path: &Path) -> Option<Mail> {
    let name = path.file_stem()?.to_string_lossy().into_owned();
    let bytes = fs::read(path).ok()?;
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "html" | "htm" => {
            let html = String::from_utf8_lossy(&bytes);
            Some(Mail::new(name, &html, Attached::new()))
        }
        "eml" => from_eml(name, &bytes),
        _ => None,
    }
}

/// About 500 KB of the kind newsletters are made of, and a table without end.
fn large() -> [Mail; 2] {
    let row = "<tr><td width=\"50%\" style=\"padding:12px\"><h3>Offer</h3><p>Warm socks for \
               <b>cold</b> days, <a href=\"https://shop.example.com\">see them</a>.</p></td>\
               <td><p>Second column with some more words to read in it.</p></td></tr>";
    let newsletter = format!("<table width=\"600\">{}</table>", row.repeat(2000));
    let endless = format!(
        "<table>{}</table>",
        "<tr><td>a</td><td>b</td></tr>".repeat(50_000)
    );
    [
        Mail::new("large 500 KB".to_owned(), &newsletter, Attached::new()),
        Mail::new("hostile huge table".to_owned(), &endless, Attached::new()),
    ]
}

/// Every mail of `folder`, by file name, and the large ones at the end.
pub fn mails(folder: &Path) -> Vec<Mail> {
    let mut paths: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect();
    paths.sort();
    let mut mails: Vec<Mail> = paths.iter().filter_map(|path| from_file(path)).collect();
    mails.extend(large());
    mails
}
