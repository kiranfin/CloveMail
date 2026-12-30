//! The full text index, kept up to date as mails arrive. Searching in it is in `search`.

use clove_core::{mail::MessageKey, mail_html};
use rusqlite::{Connection, OptionalExtension as _, params};

use crate::Result;

/// The words of a body: the plain text, or what a reader would see of the HTML.
fn body_words(db: &Connection, key: MessageKey) -> Result<String> {
    let mut query = db.prepare_cached("SELECT text, html FROM bodies WHERE message = ?1")?;
    let body: Option<(Option<String>, Option<String>)> = query
        .query_row([key.0], |row| Ok((row.get(0)?, row.get(1)?)))
        .optional()?;
    Ok(match body {
        Some((Some(text), _)) => text,
        Some((None, Some(html))) => mail_html::parse(&html).text(),
        _ => String::new(),
    })
}

/// Writes the entry of one mail anew.
pub(crate) fn reindex(db: &Connection, key: MessageKey) -> Result<()> {
    let body = body_words(db, key)?;
    db.prepare_cached("DELETE FROM search WHERE rowid = ?1")?
        .execute([key.0])?;
    db.prepare_cached(
        "INSERT INTO search (rowid, sender, recipients, subject, attachments, body)
         SELECT id, sender_name || ' ' || sender_address, recipients || ' ' || copies, subject,
                (SELECT group_concat(name, ' ') FROM attachments WHERE message = id), ?2
         FROM messages WHERE id = ?1",
    )?
    .execute(params![key.0, body])?;
    Ok(())
}
