<img src="crates/clove-app/assets/app-icon/clove-mail.svg" width="96" alt="Clove Mail icon">

# Clove Mail

A fast, calm mail client for Windows 11, written in Rust with
[GPUI](https://www.gpui.rs/). No web view, no JavaScript, and no provider or cloud AI that reads
your mails.

**Early days.** Version 0.2.0 receives and reads mail. It cannot write or send yet.

## What works

- IMAP addresses with a password or app password: GMX, Web.de, Gmail, your own domain.
- One inbox for all of them, kept up to date in the background.
- A reader for HTML and plain text mails. Pictures from the web stay blocked until you click.
- Mark as read or unread, archive, delete into the server's trash, save attachments.
- Passwords in the Windows Credential Manager.

## Planned

- Writing, replying and forwarding.
- Outlook, Hotmail and Google sign-in.
- A start page that shows what matters today, decided by rules on your PC.
- Folders, rules per address and search.

## Build

You need Windows 11 and [rustup](https://rustup.rs/). The toolchain comes from
`rust-toolchain.toml`.

```powershell
cargo run -p clove-app
```

Every component in every state:

```powershell
cargo run -p clove-app --example showcase
```

## Check

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo nextest run --workspace
cargo audit
cargo deny check
```
