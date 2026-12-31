use clove_core::mail::{
    AccountSettings, AddressColor, AddressSymbol, EmailAddress, Server, SignIn, Tls,
};
use clove_sync::SecretString;

use super::*;

fn account() -> AccountSettings {
    AccountSettings {
        address: EmailAddress::parse("jo@example.org").unwrap(),
        name: "Test".to_owned(),
        color: AddressColor::Blau,
        symbol: AddressSymbol::Home,
        server: Server {
            host: "imap.example.org".to_owned(),
            port: 993,
            tls: Tls::Direct,
        },
        user: "jo@example.org".to_owned(),
        sign_in: SignIn::Password,
    }
}

/// Against the real Credential Manager, under a name of its own.
#[test]
fn uninstalling_takes_passwords_and_folders_but_not_while_the_app_runs() {
    let root = std::env::temp_dir().join(format!("clove-removal-{}", std::process::id()));
    let (data, database) = (root.join("data"), root.join("local").join("mail.db"));
    fs::create_dir_all(&data).unwrap();
    fs::create_dir_all(root.join("local")).unwrap();
    fs::write(data.join("settings.json"), "{}").unwrap();
    MailStore::open(&database)
        .unwrap()
        .add_account(&account())
        .unwrap();
    let vault = Vault::named(&format!("CloveMail-test-removal-{}", std::process::id()));
    vault
        .save(&account(), &SecretString::from("made up"))
        .unwrap();
    vault
        .save_token(&account(), &SecretString::from("made up"))
        .unwrap();

    let running = instance::claim(&database);
    let refused = remove(&data, &database, &vault);
    let kept = vault.load(&account()).unwrap().is_some() && data.exists();
    drop(running);
    let removed = remove(&data, &database, &vault);
    let password = vault.load(&account()).unwrap().is_some();
    let token = vault.load_token(&account()).unwrap().is_some();
    // Taken away again even if the test is about to fail.
    let _ = vault.delete(&account());
    let _ = vault.delete_token(&account());

    assert!(matches!(refused, Err(RemovalError::Running)) && kept);
    assert!(removed.is_ok(), "{removed:?}");
    assert!(!password && !token && !data.exists() && !root.join("local").exists());
    fs::remove_dir_all(&root).unwrap();
}
