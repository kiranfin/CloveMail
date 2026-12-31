//! Trial B of the plan for 0.4.0: log in through the browser with a real account, look into
//! the inbox, log in for sending without sending anything, and renew the login. Run by the
//! user alone. It prints no address and no token, and removes the saved login at the end.
//!
//! `CLOVE_MS_CLIENT_ID=... cargo run -p clove-sync --example trial_login -- <address>`,
//! with `--work` for a Microsoft 365 address.

// A program for a terminal: printing is what it is for.
#![allow(clippy::print_stdout)]

use std::{env, error::Error, process::Command, sync::Arc};

use clove_core::mail::{
    AccountSettings, AddressColor, AddressSymbol, EmailAddress, Server, SignIn, Tls,
};
use clove_sync::{Connector, LOGIN_PATIENCE, Login, Proof, Provider, TokenKeeper, Vault};
use tokio::runtime::{self, Runtime};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// What is tried: the account with its server for reading, and the one for sending.
struct Trial {
    provider: Provider,
    account: AccountSettings,
    sending: Server,
}

fn variable(name: &str) -> Outcome<String> {
    env::var(name).map_err(|_| format!("set the variable {name}").into())
}

fn server(host: &str, port: u16, tls: Tls) -> Server {
    Server {
        host: host.to_owned(),
        port,
        tls,
    }
}

fn trial() -> Outcome<Trial> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let work = arguments.iter().any(|a| a == "--work");
    let address = arguments.iter().find(|a| !a.starts_with("--"));
    let address = address.ok_or("give the address as an argument")?;
    let sending = if work {
        "smtp.office365.com"
    } else {
        "smtp-mail.outlook.com"
    };
    let provider = Provider::microsoft(&variable("CLOVE_MS_CLIENT_ID")?);
    let account = AccountSettings {
        address: EmailAddress::parse(address).map_err(|_| "that is no address")?,
        name: "Trial".to_owned(),
        color: AddressColor::Blau,
        symbol: AddressSymbol::Home,
        server: server("outlook.office365.com", 993, Tls::Direct),
        user: address.clone(),
        sign_in: SignIn::Microsoft,
    };
    Ok(Trial {
        provider,
        account,
        sending: server(sending, 587, Tls::StartTls),
    })
}

fn log_in(runtime: &Runtime, trial: &Trial, vault: &Vault) -> Outcome<Proof> {
    let tokens = runtime.block_on(async {
        let page = "You can close this window.";
        let login = Login::start(trial.provider.clone(), trial.account.address.as_str(), page);
        let login = login.await?;
        println!(
            "The browser opens. If it does not, open this address:\n{}",
            login.url()
        );
        let opened = Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", login.url()])
            .spawn();
        if opened.is_err() {
            println!("The browser could not be started.");
        }
        login.finish(LOGIN_PATIENCE).await
    })?;
    let keeper = TokenKeeper::after_login(
        trial.provider.clone(),
        vault.clone(),
        trial.account.clone(),
        tokens,
    )?;
    Ok(Proof::Login(Arc::new(keeper)))
}

fn report<T, E: std::fmt::Display>(what: &str, result: Result<T, E>) -> Option<T> {
    match result {
        Ok(value) => {
            println!("OK      {what}");
            Some(value)
        }
        Err(error) => {
            println!("FAILED  {what}: {error}");
            None
        }
    }
}

fn run(runtime: &Runtime, trial: &Trial, vault: &Vault) -> Outcome<()> {
    let proof = log_in(runtime, trial, vault);
    let Some(proof) = report("login in the browser", proof) else {
        return Ok(());
    };
    let connector = Connector::new()?;
    let count = runtime.block_on(async {
        let mut session = connector.connect(&trial.account, &proof).await?;
        let count = session.inbox_size().await?;
        session.logout().await.map(|()| count)
    });
    if let Some(count) = report("reading over IMAP", count) {
        println!("        the inbox holds {count} mails");
    }
    let sending = connector.check_sending(&trial.account, &trial.sending, &proof);
    report("login for sending over SMTP (nothing is sent)", sending);
    let fresh = TokenKeeper::new(trial.provider.clone(), vault.clone(), trial.account.clone());
    report("renewing the login", runtime.block_on(fresh.access()));
    Ok(())
}

fn main() -> Outcome<()> {
    let trial = trial()?;
    let vault = Vault::named("CloveMail-trial");
    let runtime = runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let done = run(&runtime, &trial, &vault);
    vault.delete_token(&trial.account)?;
    done
}
