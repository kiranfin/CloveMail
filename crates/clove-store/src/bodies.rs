//! The content of mails, loaded after their headers.

use clove_core::mail::{Attachment, Body, FolderId, InlinePicture, MessageKey, ReplyHeaders};
use rusqlite::{OptionalExtension as _, Row, params};

use crate::{
    MailStore, Result,
    index::reindex,
    rows::{joined, split},
};

/// The headers for answers, `None` where they were never read.
fn headers(row: &Row) -> rusqlite::Result<Option<ReplyHeaders>> {
    let Some(reply_to) = row.get::<_, Option<String>>("reply_to")? else {
        return Ok(None);
    };
    let references: Option<String> = row.get("refs")?;
    Ok(Some(ReplyHeaders {
        reply_to: split(&reply_to),
        references: references
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect(),
        list: row.get("list")?,
    }))
}

/// The largest mail whose content is fetched without being asked for, in bytes.
const UNASKED: u32 = 50 * 1024 * 1024;

impl MailStore {
    /// Saves the content of a mail with the list of its files and its first words. Nothing
    /// happens if the mail is gone meanwhile.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn save_body(
        &mut self,
        key: MessageKey,
        body: &Body,
        attachments: &[Attachment],
        preview: &str,
    ) -> Result<()> {
        let change = self.db.transaction()?;
        let found = change.execute(
            "UPDATE messages SET preview = ?2 WHERE id = ?1",
            params![key.0, preview],
        )?;
        if found == 0 {
            return Ok(());
        }
        let headers = body.headers.as_ref();
        change.execute(
            "INSERT OR REPLACE INTO bodies (message, text, html, reply_to, refs, list)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                key.0,
                body.text,
                body.html,
                headers.map(|h| joined(&h.reply_to)),
                headers.map(|h| h.references.join("\n")),
                headers.and_then(|h| h.list.as_deref()),
            ],
        )?;
        change.execute("DELETE FROM pictures WHERE message = ?1", [key.0])?;
        for picture in &body.pictures {
            // Two parts may claim one name; the first one counts.
            change.execute(
                "INSERT OR IGNORE INTO pictures (message, cid, data) VALUES (?1, ?2, ?3)",
                params![key.0, picture.id, picture.data],
            )?;
        }
        change.execute("DELETE FROM attachments WHERE message = ?1", [key.0])?;
        for file in attachments {
            change.execute(
                "INSERT INTO attachments (message, name, media_type, size, part)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    key.0,
                    file.name,
                    file.media_type,
                    file.size.cast_signed(),
                    file.part
                ],
            )?;
        }
        reindex(&change, key)?;
        change.commit()?;
        Ok(())
    }

    /// The content of a mail, if it was loaded already.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn body(&self, key: MessageKey) -> Result<Option<Body>> {
        let found = self.db.query_row(
            "SELECT text, html, reply_to, refs, list FROM bodies WHERE message = ?1",
            [key.0],
            |row| {
                Ok(Body {
                    text: row.get(0)?,
                    html: row.get(1)?,
                    pictures: Vec::new(),
                    headers: headers(row)?,
                })
            },
        );
        let Some(mut body) = found.optional()? else {
            return Ok(None);
        };
        body.pictures = self.pictures(key)?;
        Ok(Some(body))
    }

    fn pictures(&self, key: MessageKey) -> Result<Vec<InlinePicture>> {
        let mut query = self
            .db
            .prepare("SELECT cid, data FROM pictures WHERE message = ?1 ORDER BY cid")?;
        let found = query.query_map([key.0], |row| {
            Ok(InlinePicture {
                id: row.get(0)?,
                data: row.get(1)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// The files of a mail, in the order of its parts.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn attachments(&self, key: MessageKey) -> Result<Vec<Attachment>> {
        let mut query = self.db.prepare(
            "SELECT name, media_type, size, part FROM attachments
             WHERE message = ?1 ORDER BY part",
        )?;
        let found = query.query_map([key.0], |row| {
            Ok(Attachment {
                name: row.get(0)?,
                media_type: row.get(1)?,
                size: row.get::<_, i64>(2)?.cast_unsigned(),
                part: row.get(3)?,
            })
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }

    /// The mails received since `since` whose content is still missing, each with its
    /// server number, the newest first. A very large one is left out: it would be held in
    /// memory whole, and is fetched when the user opens it.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn without_body(&self, folder: FolderId, since: i64) -> Result<Vec<(MessageKey, u32)>> {
        let mut query = self.db.prepare(
            "SELECT id, uid FROM messages WHERE folder = ?1 AND uid > 0 AND received >= ?2
             AND size <= ?3 AND NOT EXISTS (SELECT 1 FROM bodies WHERE message = messages.id)
             ORDER BY received DESC, id DESC",
        )?;
        let found = query.query_map(params![folder.0, since, UNASKED], |row| {
            Ok((MessageKey(row.get(0)?), row.get(1)?))
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use clove_core::mail::Mailbox;

    use super::*;
    use crate::testing::{Scratch, count, envelope, hits, inbox, save};

    fn file() -> Attachment {
        Attachment {
            name: "Rechnung.pdf".to_owned(),
            media_type: "application/pdf".to_owned(),
            size: 1234,
            part: 2,
        }
    }

    #[test]
    fn a_very_large_mail_is_not_fetched_without_being_asked_for() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        let mut largest = envelope(1, "large");
        largest.envelope.size = UNASKED;
        let mut too_large = envelope(2, "too large");
        too_large.envelope.size = UNASKED + 1;
        let key = save(&mut store, folder, &largest).unwrap();
        save(&mut store, folder, &too_large);

        assert_eq!(store.without_body(folder, 0).unwrap(), [(key, 1)]);
    }

    #[test]
    fn content_and_files_come_back_and_are_found_by_their_words() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        let key = save(&mut store, folder, &envelope(1, "Betreff")).unwrap();
        assert_eq!(store.without_body(folder, 0).unwrap(), [(key, 1)]);
        assert_eq!(store.body(key).unwrap(), None);
        let body = Body {
            text: None,
            html: Some("<p>Grüße vom <b>Nordpol</b></p><script>geheim</script>".to_owned()),
            pictures: vec![InlinePicture {
                id: "bild@x".to_owned(),
                data: vec![1, 2, 3],
            }],
            headers: Some(ReplyHeaders {
                reply_to: vec![Mailbox::new("Desk", "desk@example.org")],
                references: vec!["a@x".to_owned(), "b@x".to_owned()],
                list: Some("list@example.org".to_owned()),
            }),
        };

        store.save_body(key, &body, &[file()], "Grüße").unwrap();

        assert_eq!(store.body(key).unwrap(), Some(body));
        assert_eq!(store.attachments(key).unwrap(), [file()]);
        assert!(store.message(key).unwrap().unwrap().has_attachments);
        assert_eq!(store.without_body(folder, 0).unwrap().len(), 0);
        for word in ["nordpol", "gruße", "rechnung", "betreff"] {
            assert_eq!(hits(&store, word), 1, "{word}");
        }
        assert_eq!(hits(&store, "geheim"), 0);
    }

    #[test]
    fn content_of_a_mail_that_is_gone_is_dropped() {
        let scratch = Scratch::new();
        let mut store = scratch.store();

        store
            .save_body(MessageKey(5), &Body::default(), &[file()], "x")
            .unwrap();

        assert_eq!(count(&store, "bodies"), 0);
    }

    #[test]
    fn only_recent_mails_are_asked_for() {
        let scratch = Scratch::new();
        let mut store = scratch.store();
        let (_, folder) = inbox(&mut store);
        for uid in [1, 5, 9] {
            save(&mut store, folder, &envelope(uid, "x"));
        }

        let missing = store.without_body(folder, 5).unwrap();
        assert_eq!(missing.iter().map(|m| m.1).collect::<Vec<_>>(), [9, 5]);
    }
}
