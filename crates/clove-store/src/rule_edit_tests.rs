use clove_core::{
    mail::{Action, FolderId, FolderRole},
    rules::{Compare, Condition, Deed, Matching, Part, RuleDefinition},
};

use crate::{
    ListedFolder, MailStore,
    testing::{Scratch, envelope, inbox, save, settings},
};

fn rule(word: &str, deeds: Vec<Deed>) -> RuleDefinition {
    RuleDefinition {
        matching: Matching::All,
        conditions: vec![Condition::Words {
            part: Part::Subject,
            compare: Compare::Contains,
            value: word.to_owned(),
        }],
        deeds,
        folder: None,
    }
}

fn words(store: &MailStore, account: clove_core::mail::AccountId) -> Vec<String> {
    let rules = store.rules(account).unwrap().into_iter();
    rules
        .map(|rule| match &rule.definition.conditions[0] {
            Condition::Words { value, .. } => value.clone(),
            _ => String::new(),
        })
        .collect()
}

#[test]
fn rules_are_changed_ordered_switched_and_removed() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, _) = inbox(&mut store);
    let [a, b, c] = ["a", "b", "c"].map(|word| {
        store
            .add_rule(account, &rule(word, vec![Deed::Star]))
            .unwrap()
    });

    store.move_rule(account, c, true).unwrap();
    store.move_rule(account, a, true).unwrap();
    assert_eq!(words(&store, account), ["a", "c", "b"]);
    store.move_rule(account, a, false).unwrap();
    store.move_rule(account, b, false).unwrap();
    assert_eq!(words(&store, account), ["c", "a", "b"]);

    store
        .change_rule(a, &rule("new", vec![Deed::Star]))
        .unwrap();
    store.switch_rule(a, false).unwrap();
    store.remove_rule(c).unwrap();

    assert_eq!(words(&store, account), ["new", "b"]);
    assert!(!store.rules(account).unwrap()[0].enabled);
}

fn folder(name: &str, role: Option<FolderRole>) -> ListedFolder {
    ListedFolder {
        name: name.to_owned(),
        role,
        delimiter: Some("/".to_owned()),
        selectable: true,
    }
}

#[test]
fn copies_are_off_and_find_the_folder_of_the_same_name() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (from, _) = inbox(&mut store);
    let mut other = settings();
    other.user = "other@example.org".to_owned();
    let to = store.add_account(&other).unwrap();
    let there = [folder("Rechnungen", None), folder("Laden", None)];
    store.set_folders(from, &there).unwrap();
    store.set_folders(to, &there[..1]).unwrap();
    let ids: Vec<FolderId> = ["Rechnungen", "Laden"]
        .map(|name| {
            let folders = store.folders(from).unwrap();
            folders.iter().find(|f| f.name == name).unwrap().id
        })
        .into();
    for &id in &ids {
        store
            .add_rule(from, &rule("x", vec![Deed::MoveTo(id)]))
            .unwrap();
    }

    assert_eq!(store.copy_rules(from, to).unwrap(), 2);

    let bills = store.folders(to).unwrap();
    let bills = bills.iter().find(|f| f.name == "Rechnungen").unwrap().id;
    let copies = store.rules(to).unwrap();
    assert!(copies.iter().all(|rule| !rule.enabled));
    assert_eq!(copies[0].definition.deeds, [Deed::MoveTo(bills)]);
    assert!(copies[1].is_broken(&[bills]));
    assert_eq!(copies[1].definition.folder.as_deref(), Some("Laden"));
}

#[test]
fn applying_marks_the_mail_and_writes_it_down() {
    let scratch = Scratch::new();
    let mut store = scratch.store();
    let (account, folder) = inbox(&mut store);
    let key = save(&mut store, folder, &envelope(1, "Zebra")).unwrap();
    let id = store
        .add_rule(account, &rule("Zebra", vec![Deed::Star]))
        .unwrap();

    store.apply_rule(key, id, &[Action::Star], 100).unwrap();

    assert!(store.message(key).unwrap().unwrap().flags.flagged);
    assert!(store.inbox(i64::MAX).unwrap()[0].flagged);
    let history = store.rule_history(account).unwrap();
    assert_eq!(history[0].1.as_deref(), Some("Zebra"));
    assert_eq!(history[0].0.action, Action::Star);
    assert_eq!(store.own_addresses().unwrap(), ["jo@example.org"]);
}
