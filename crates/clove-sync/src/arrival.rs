//! What happens to a mail that is new in an inbox, after it is stored. The order is written
//! down here and nowhere else: the spam check comes first, then the rules, then importance,
//! and later the notification (0.6.0).

use clove_core::{
    mail::{AccountId, FolderId, Message},
    mail_html,
    rules::{Condition, Facts, Rule, evaluate},
};
use clove_store::{Folder, MailStore, Waiting};
use jiff::tz::TimeZone;

use crate::{
    ConnectError, Session, SyncError,
    push::{Turned, push},
    read,
};

/// What became of the new mails.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Arrived {
    /// How many left the inbox.
    pub(crate) moved: usize,
    /// The changes the server would not take.
    pub(crate) turned: Turned,
}

/// What the rules of one address are applied with.
struct Rules {
    running: Vec<Rule>,
    /// The folders of the address that can take mails.
    folders: Vec<FolderId>,
    mine: Vec<String>,
}

impl Rules {
    fn read(store: &MailStore, account: AccountId) -> Result<Self, SyncError> {
        let folders = store.folders(account)?.into_iter();
        let folders = folders.filter(|folder| folder.selectable);
        let mut running = store.rules(account)?;
        running.retain(|rule| rule.enabled);
        Ok(Self {
            running,
            folders: folders.map(|folder| folder.id).collect(),
            mine: store.own_addresses()?,
        })
    }

    fn need_content(&self) -> bool {
        let conditions = self.running.iter().flat_map(|r| &r.definition.conditions);
        conditions.into_iter().any(Condition::needs_content)
    }

    /// Does with one mail what the rules say. Returns whether it left the inbox.
    fn run(&self, store: &mut MailStore, mail: &Message, now: i64) -> Result<bool, SyncError> {
        let text = if self.need_content() {
            let body = store.body(mail.key)?.unwrap_or_default();
            mail_html::readable(body.text.as_deref(), body.html.as_deref())
        } else {
            String::new()
        };
        let facts = Facts {
            envelope: &mail.envelope,
            text: &text,
            has_attachments: mail.has_attachments,
            mine: &self.mine,
            known_sender: store.written_to(mail.envelope.from.address())?,
        };
        let actions = evaluate(&self.running, &facts, &self.folders);
        Ok(store.run_rules(mail.key, &actions, now)?)
    }
}

/// Loads the content of a waiting mail, if it is not there. `false` if it cannot be had now:
/// the mail waits then, rather than pass a condition nobody could check.
async fn have_content(
    session: &mut Session,
    store: &mut MailStore,
    waiting: Waiting,
) -> Result<bool, SyncError> {
    if store.body(waiting.key)?.is_some() {
        return Ok(true);
    }
    let raw = match session.whole(waiting.uid).await {
        Ok(raw) => raw,
        Err(ConnectError::Refused) => None,
        Err(error) => return Err(error.into()),
    };
    let Some(raw) = raw else {
        tracing::warn!("the content of a new mail could not be loaded");
        return Ok(false);
    };
    let content = read::content(&raw);
    store.save_body(
        waiting.key,
        &content.body,
        &content.attachments,
        &content.preview,
    )?;
    Ok(true)
}

/// Sees to the new mails of the inbox, which is open and was just looked at as a whole.
pub(crate) async fn arrive(
    session: &mut Session,
    store: &mut MailStore,
    account: AccountId,
    inbox: &Folder,
    now: i64,
) -> Result<Arrived, SyncError> {
    let waiting = store.awaiting_rules(inbox.id)?;
    let mut arrived = Arrived::default();
    if waiting.is_empty() {
        return Ok(arrived);
    }
    let rules = Rules::read(store, account)?;
    let judging = store.spam_ready()?;
    let zone = TimeZone::system();
    for one in waiting {
        let needed = rules.need_content();
        let there = (needed || judging) && have_content(session, store, one).await?;
        // The spam check makes do with the header, a rule about the text waits.
        if needed && !there {
            continue;
        }
        if judging {
            store.judge(one.key)?;
            // Spam that was moved is none of the rules' business.
            if store.file_spam(one.key)? {
                arrived.moved += 1;
                continue;
            }
        }
        // One that went meanwhile has nothing left to do.
        if let Some(mail) = store.message(one.key)? {
            arrived.moved += usize::from(rules.run(store, &mail, now)?);
        }
        // At once, without waiting for the look at what is left to judge.
        store.judge_importance(one.key, &zone)?;
    }
    if !store.pending_actions(inbox.id)?.is_empty() {
        session.open(&inbox.name, true).await?;
        arrived.turned = push(session, store, inbox).await?;
    }
    Ok(arrived)
}

#[cfg(test)]
mod tests;
