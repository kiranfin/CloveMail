//! The HTML of a mail as its sender designed it, for a browser: everything that runs, loads or
//! sends something is taken out, and a content policy forbids it a second time. Unlike the
//! block model it keeps style sheets, which is what makes it the way out for a mail that the
//! reader shows badly.

use markup5ever_rcdom::{Handle, NodeData};

use std::fmt::Write as _;

use super::{
    element::safe_link,
    image::data_url,
    limits::{self, MAX_DEPTH},
    to_html,
};
use crate::mail::InlinePicture;

/// Nothing is loaded from anywhere. Pictures the mail carries in itself are fine. The browser
/// is also not to look up the hosts of links ahead of a click, which would tell their owner
/// that the mail is being read.
const POLICY: &str = "<!doctype html><meta charset=\"utf-8\"><meta \
    http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; \
    style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\">\
    <meta name=\"referrer\" content=\"no-referrer\">\
    <meta http-equiv=\"x-dns-prefetch-control\" content=\"off\">";

/// Elements that are written out. Others give way to what is inside them.
const KEPT: &[&str] = &[
    "a",
    "abbr",
    "address",
    "article",
    "aside",
    "b",
    "big",
    "blockquote",
    "br",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "dd",
    "del",
    "div",
    "dl",
    "dt",
    "em",
    "figcaption",
    "figure",
    "font",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "i",
    "img",
    "ins",
    "li",
    "main",
    "nav",
    "ol",
    "p",
    "pre",
    "q",
    "s",
    "section",
    "small",
    "span",
    "strike",
    "strong",
    "sub",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "u",
    "ul",
];

/// Never written out, with everything inside.
const DROPPED: &[&str] = &[
    "script", "title", "template", "iframe", "frame", "object", "embed", "applet", "svg", "math",
    "video", "audio", "canvas", "select", "textarea", "input", "noscript", "noembed", "noframes",
    "map",
];

/// Attributes that only say how something looks.
const LOOKS: &[&str] = &[
    "align",
    "alt",
    "bgcolor",
    "border",
    "cellpadding",
    "cellspacing",
    "class",
    "color",
    "colspan",
    "dir",
    "face",
    "height",
    "id",
    "rowspan",
    "size",
    "style",
    "valign",
    "width",
];

const VOID: &[&str] = &["br", "col", "hr", "img"];

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Cleans `html` for a browser. The `pictures` the mail brought along are written into it.
#[must_use]
pub fn original(html: &str, pictures: &[InlinePicture]) -> String {
    let mut out = POLICY.to_owned();
    let mut writer = Writer {
        out: &mut out,
        attached: pictures,
        depth: 0,
        too_deep: false,
    };
    let read = limits::tree(html).map(|tree| writer.node(&tree.document));
    if read.is_none() || writer.too_deep {
        out.truncate(POLICY.len());
        out.push_str(&to_html(&limits::bare_text(html)));
    }
    out
}

/// What goes through the tree and writes what is allowed.
struct Writer<'a> {
    out: &'a mut String,
    attached: &'a [InlinePicture],
    depth: usize,
    /// Set once something lies deeper than is walked.
    too_deep: bool,
}

impl Writer<'_> {
    fn children(&mut self, node: &Handle) {
        for child in node.children.borrow().iter() {
            self.node(child);
        }
    }

    fn node(&mut self, node: &Handle) {
        if self.depth >= MAX_DEPTH {
            self.too_deep = true;
            return;
        }
        self.depth += 1;
        match &node.data {
            NodeData::Text { contents } => self.out.push_str(&escaped(&contents.borrow())),
            NodeData::Element { name, .. } => {
                let name: &str = &name.local;
                if name == "style" {
                    write_sheet(self.out, node);
                } else if KEPT.contains(&name) {
                    self.element(name, node);
                } else if !DROPPED.contains(&name) {
                    self.children(node);
                }
            }
            NodeData::Document => self.children(node),
            _ => {}
        }
        self.depth -= 1;
    }

    fn element(&mut self, name: &str, node: &Handle) {
        self.out.push('<');
        self.out.push_str(name);
        write_attributes(self.out, name, node, self.attached);
        self.out.push('>');
        if VOID.contains(&name) {
            return;
        }
        self.children(node);
        self.out.push_str("</");
        self.out.push_str(name);
        self.out.push('>');
    }
}

/// A style sheet as it is: the parser ends it at the first closing tag, so nothing in it can
/// leave it, and the policy stops what it would load.
fn write_sheet(out: &mut String, node: &Handle) {
    out.push_str("<style>");
    for child in node.children.borrow().iter() {
        if let NodeData::Text { contents } = &child.data {
            out.push_str(&contents.borrow());
        }
    }
    out.push_str("</style>");
}

fn write_attributes(out: &mut String, element: &str, node: &Handle, attached: &[InlinePicture]) {
    let NodeData::Element { attrs, .. } = &node.data else {
        return;
    };
    for attribute in attrs.borrow().iter() {
        let name: &str = &attribute.name.local;
        let value = match (element, name) {
            ("a", "href") => safe_link(&attribute.value),
            ("img", "src") => picture(&attribute.value, attached),
            _ => LOOKS.contains(&name).then(|| attribute.value.to_string()),
        };
        if let Some(value) = value {
            // Writing into a `String` cannot fail.
            let _ = write!(out, " {name}=\"{}\"", escaped(&value));
        }
    }
}

/// Only pictures the mail brought along keep their source.
fn picture(source: &str, attached: &[InlinePicture]) -> Option<String> {
    let source = source.trim();
    let after = |scheme: &str| {
        let head = source.get(..scheme.len())?;
        head.eq_ignore_ascii_case(scheme)
            .then(|| &source[scheme.len()..])
    };
    if after("data:image/").is_some() {
        return Some(source.to_owned());
    }
    let id = after("cid:")?;
    let found = attached.iter().find(|picture| picture.id == id)?;
    Some(data_url(&found.data))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cleaned(html: &str) -> String {
        let pictures = [InlinePicture {
            id: "a@b".to_owned(),
            data: b"GIF8".to_vec(),
        }];
        let out = original(html, &pictures);
        out.strip_prefix(POLICY).unwrap().to_owned()
    }

    #[test]
    fn the_looks_stay_and_so_do_links_and_own_pictures() {
        let out = cleaned(
            "<style>.a{color:red}</style><p class=a style=\"margin:0\">\
             <a href=\"https://a.example\">x</a><img src=\"cid:a@b\" alt=y></p>",
        );

        assert!(out.contains("<style>.a{color:red}</style>"), "{out}");
        assert!(out.contains("<p class=\"a\" style=\"margin:0\">"), "{out}");
        assert!(out.contains("<a href=\"https://a.example\">x</a>"), "{out}");
        assert!(
            out.contains("<img src=\"data:image/gif;base64,R0lGOA==\" alt=\"y\">"),
            "{out}"
        );
    }

    #[test]
    fn nothing_that_runs_loads_or_sends_is_left() {
        let out = cleaned(
            "<meta http-equiv=refresh content=\"0;url=https://t.example\">\
             <link rel=stylesheet href=https://t.example/a.css>\
             <base href=https://t.example><script>steal()</script>\
             <img src=https://t.example/p.gif onerror=steal() srcset=https://t.example/2x>\
             <a href=\"javascript:steal()\" onclick=steal() ping=https://t.example>y</a>\
             <form action=https://t.example><input name=p><button>go</button></form>\
             <iframe src=https://t.example></iframe><video poster=https://t.example/x></video>\
             <table background=https://t.example/b.png><tr><td>z</td></tr></table>",
        );

        assert!(!out.contains("t.example"), "{out}");
        assert!(!out.contains("steal"), "{out}");
        assert!(
            out.contains('y') && out.contains("go") && out.contains('z'),
            "{out}"
        );
    }

    #[test]
    fn the_browser_is_told_to_look_nothing_up_ahead() {
        let out = original("<a href=\"https://t.example\">x</a>", &[]);

        let told = out.find("x-dns-prefetch-control\" content=\"off\"");
        assert!(
            told.is_some_and(|at| Some(at) < out.find("t.example")),
            "{out}"
        );
    }

    #[test]
    fn text_stays_text_and_deep_nesting_is_read_as_bare_words() {
        assert!(cleaned("&lt;script&gt;").contains("&lt;script&gt;"));

        let deep = format!("{}word", "<div>".repeat(100_000));
        assert!(cleaned(&deep).contains("word"));
    }
}
