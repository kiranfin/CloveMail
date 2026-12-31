//! The content of a mail: its text, the HTML made from it and the attached files.

use clove_core::{compose::to_html, mail::safe_file_name};
use lettre::message::{
    Attachment, Body, MultiPart, SinglePart,
    header::{ContentTransferEncoding, ContentType},
};

/// A file that goes with a mail.
pub struct OutgoingFile {
    /// Its name. A folder in front of it is left out.
    pub name: String,
    /// Its media type, such as `application/pdf`.
    pub media_type: String,
    /// The file itself.
    pub data: Vec<u8>,
}

/// A whole mail may not be packed like other files. It goes as it is, or as a plain file if
/// its lines do not allow that.
fn attached_mail(name: String, data: &[u8]) -> Option<SinglePart> {
    let kind = ContentType::parse("message/rfc822").ok()?;
    let as_it_is = [
        ContentTransferEncoding::SevenBit,
        ContentTransferEncoding::EightBit,
    ];
    let body = as_it_is
        .into_iter()
        .find_map(|how| Body::new_with_encoding(data.to_vec(), how).ok())?;
    Some(Attachment::new(name).body(body, kind))
}

fn attached(file: &OutgoingFile) -> Option<SinglePart> {
    let name = safe_file_name(&file.name);
    let is_mail = file.media_type.eq_ignore_ascii_case("message/rfc822");
    if let Some(part) = is_mail
        .then(|| attached_mail(name.clone(), &file.data))
        .flatten()
    {
        return Some(part);
    }
    let wanted = ContentType::parse(&file.media_type)
        .ok()
        .filter(|_| !is_mail);
    let kind = match wanted {
        Some(kind) => kind,
        None => ContentType::parse("application/octet-stream").ok()?,
    };
    Some(Attachment::new(name).body(file.data.clone(), kind))
}

/// What stands below the headers.
pub(super) enum Content {
    One(SinglePart),
    Several(MultiPart),
}

/// Plain text alone, or with its HTML, and the files around both. `None` if a part cannot
/// be made, which only a broken media type table could cause.
pub(super) fn content(text: &str, files: &[OutgoingFile]) -> Option<Content> {
    let written = match to_html(text) {
        Some(html) => Content::Several(MultiPart::alternative_plain_html(text.to_owned(), html)),
        None => Content::One(SinglePart::plain(text.to_owned())),
    };
    if files.is_empty() {
        return Some(written);
    }
    let mut mixed = match written {
        Content::One(part) => MultiPart::mixed().singlepart(part),
        Content::Several(parts) => MultiPart::mixed().multipart(parts),
    };
    for file in files {
        mixed = mixed.singlepart(attached(file)?);
    }
    Some(Content::Several(mixed))
}
