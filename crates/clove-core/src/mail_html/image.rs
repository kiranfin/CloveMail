//! Pictures: what they are and where their bytes would come from.

/// A picture in a mail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Where its bytes are.
    pub source: PictureSource,
    /// The words that stand for it.
    pub alt: String,
    /// Wanted width in pixels.
    pub width: Option<u16>,
    /// Wanted height in pixels.
    pub height: Option<u16>,
    /// Where a click leads.
    pub link: Option<String>,
}

/// Where the bytes of a picture are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PictureSource {
    /// A part of the same mail, by its `Content-ID`.
    Attached(String),
    /// Written into the HTML itself.
    Inline(Vec<u8>),
    /// On a server. Asking for it tells the sender that the mail was opened.
    Remote(String),
}

impl PictureSource {
    /// `None` for anything else, such as `file:` or a path: those are never touched.
    pub(super) fn of(address: &str) -> Option<Self> {
        let address = address.trim();
        let after = |scheme: &str| {
            let head = address.get(..scheme.len())?;
            head.eq_ignore_ascii_case(scheme)
                .then(|| &address[scheme.len()..])
        };
        if let Some(id) = after("cid:") {
            return Some(Self::Attached(id.to_owned()));
        }
        if let Some(data) = after("data:image/") {
            let (_, encoded) = data.split_once(";base64,")?;
            return base64(encoded).map(Self::Inline);
        }
        (after("https://").is_some() || after("http://").is_some())
            .then(|| Self::Remote(address.to_owned()))
    }
}

/// Six bits of one base64 character.
fn sextet(c: u8) -> Option<u32> {
    let value = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

fn base64(encoded: &str) -> Option<Vec<u8>> {
    let characters = encoded
        .bytes()
        .filter(|c| !c.is_ascii_whitespace() && *c != b'=');
    let (mut bytes, mut held, mut bits) = (Vec::new(), 0_u32, 0_u32);
    for c in characters {
        held = (held << 6 | sextet(c)?) & 0x00ff_ffff;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((held >> bits).to_le_bytes()[0]);
        }
    }
    Some(bytes)
}
