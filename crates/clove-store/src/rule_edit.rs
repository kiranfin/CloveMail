//! What the user does with rules: change, order, copy and apply them.

use clove_core::{
    mail::{AccountId, Action, EmailAddress, FolderId, MessageKey},
    rules::{Deed, RuleDefinition, RuleId},
};
use rusqlite::params;

use crate::{Folder, Logged, MailStore, Result, actions::perform, rules};

/// Where the rules of another address move to, if it has no such folder: nowhere, so that the
/// copy pauses and says which folder is missing.
const NOWHERE: FolderId = FolderId(0);

/// The folder of `there` that stands for `wanted`: the one of the same use, else of the
/// same name.
fn counterpart(wanted: &Folder, there: &[Folder]) -> Option<FolderId> {
    let by_role = there
        .iter()
        .find(|folder| wanted.role.is_some() && folder.role == wanted.role);
    let found = by_role.or_else(|| there.iter().find(|folder| folder.name == wanted.name));
    found.filter(|folder| folder.selectable).map(|f| f.id)
}

fn retarget(mut rule: RuleDefinition, from: &[Folder], to: &[Folder]) -> RuleDefinition {
    for deed in &mut rule.deeds {
        if let Deed::MoveTo(folder) = deed {
            let wanted = from.iter().find(|one| one.id == *folder);
            if rule.folder.is_none() {
                rule.folder = wanted.map(|one| one.name.clone());
            }
            *folder = wanted
                .and_then(|wanted| counterpart(wanted, to))
                .unwrap_or(NOWHERE);
        }
    }
    rule
}

impl MailStore {
    /// Changes what a rule says. Where it runs stays.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn change_rule(&mut self, id: RuleId, rule: &RuleDefinition) -> Result<()> {
        self.db.execute(
            "UPDATE rules SET definition = ?2 WHERE id = ?1",
            params![id.0, rule.to_json()],
        )?;
        Ok(())
    }

    /// Switches a rule on or off.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn switch_rule(&mut self, id: RuleId, on: bool) -> Result<()> {
        self.db.execute(
            "UPDATE rules SET enabled = ?2 WHERE id = ?1",
            params![id.0, on],
        )?;
        Ok(())
    }

    /// Deletes a rule. What it did stays in the log.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn remove_rule(&mut self, id: RuleId) -> Result<()> {
        self.db.execute("DELETE FROM rules WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Lets a rule run one place earlier, or later. The first and the last stay.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn move_rule(&mut self, account: AccountId, id: RuleId, earlier: bool) -> Result<()> {
        let mut order: Vec<RuleId> = self.rules(account)?.iter().map(|rule| rule.id).collect();
        let Some(at) = order.iter().position(|&one| one == id) else {
            return Ok(());
        };
        let other = if earlier {
            at.checked_sub(1)
        } else {
            Some(at + 1).filter(|&next| next < order.len())
        };
        let Some(other) = other else {
            return Ok(());
        };
        order.swap(at, other);
        let change = self.db.transaction()?;
        for (position, rule) in (1i64..).zip(&order) {
            change.execute(
                "UPDATE rules SET position = ?2 WHERE id = ?1",
                params![rule.0, position],
            )?;
        }
        change.commit()?;
        Ok(())
    }

    /// Puts copies of the rules of `from` behind those of `to`, switched off, so that each is
    /// looked at before it runs. Returns how many there are.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn copy_rules(&mut self, from: AccountId, to: AccountId) -> Result<usize> {
        let rules = self.rules(from)?;
        let (here, there) = (self.folders(from)?, self.folders(to)?);
        for rule in &rules {
            let copy = retarget(rule.definition.clone(), &here, &there);
            let id = self.add_rule(to, &copy)?;
            self.switch_rule(id, false)?;
        }
        Ok(rules.len())
    }

    /// Does with a mail that is there what the user asked a rule to do, and writes it down.
    ///
    /// # Errors
    ///
    /// If the database fails. Nothing is changed then.
    pub fn apply_rule(
        &mut self,
        key: MessageKey,
        rule: RuleId,
        actions: &[Action],
        now: i64,
    ) -> Result<()> {
        let change = self.db.transaction()?;
        for &action in actions {
            rules::log(&change, key, (rule, action), now)?;
            perform(&change, key, action)?;
        }
        if !actions.is_empty() {
            rules::done(&change, key)?;
        }
        change.commit()?;
        Ok(())
    }

    /// What the rules of an address did, the newest first, each with the subject of its
    /// mail, or `None` where the mail is not here any more.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn rule_history(&self, account: AccountId) -> Result<Vec<(Logged, Option<String>)>> {
        let mut subject = self
            .db
            .prepare("SELECT subject FROM messages WHERE id = ?1")?;
        self.rule_log(account)?
            .into_iter()
            .map(|logged| {
                let mut found = subject.query([logged.message.0])?;
                let found = found.next()?.map(|row| row.get(0)).transpose()?;
                Ok((logged, found))
            })
            .collect()
    }

    /// Every address the user writes from, which rules compare recipients with.
    ///
    /// # Errors
    ///
    /// If the database fails.
    pub fn own_addresses(&self) -> Result<Vec<String>> {
        let mut mine = Vec::new();
        for account in self.accounts()? {
            mine.push(account.settings.address.as_str().to_owned());
            let aliases = self.send_settings(account.id)?.aliases;
            mine.extend(aliases.iter().map(EmailAddress::as_str).map(str::to_owned));
        }
        Ok(mine)
    }
}

#[cfg(test)]
#[path = "rule_edit_tests.rs"]
mod tests;
