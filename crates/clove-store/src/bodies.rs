//! The content of mails, loaded after their headers.

use clove_core::mail::{Attachment, Body, FolderId, InlinePicture, MessageKey};
use rusqlite::{OptionalExtension as _, params};

use crate::{MailStore, Result, index::reindex};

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
        change.execute(
            "INSERT OR REPLACE INTO bodies (message, text, html) VALUES (?1, ?2, ?3)",
            params![key.0, body.text, body.html],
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
            "SELECT text, html FROM bodies WHERE message = ?1",
            [key.0],
            |row| {
                Ok(Body {
                    text: row.get(0)?,
                    html: row.get(1)?,
                    pictures: Vec::new(),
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
    /// server number, the newest first.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn without_body(&self, folder: FolderId, since: i64) -> Result<Vec<(MessageKey, u32)>> {
        let mut query = self.db.prepare(
            "SELECT id, uid FROM messages WHERE folder = ?1 AND received >= ?2
             AND NOT EXISTS (SELECT 1 FROM bodies WHERE message = messages.id)
             ORDER BY received DESC, id DESC",
        )?;
        let found = query.query_map(params![folder.0, since], |row| {
            Ok((MessageKey(row.get(0)?), row.get(1)?))
        })?;
        Ok(found.collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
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
