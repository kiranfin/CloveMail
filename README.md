<img src="crates/clove-app/assets/app-icon/clove-mail.svg" width="96" alt="Clove Mail icon">

# Clove Mail

A fast, calm mail client for Windows 11, written in Rust with
[GPUI](https://www.gpui.rs/). No web view, no JavaScript, and no provider or cloud AI that reads
your mails.

**Early days.** Version 0.3.0 receives, reads, writes and sends mail for addresses that log in with
a password.

## What works

- IMAP addresses with a password or app password: GMX, Web.de, Gmail, your own domain.
- One inbox for all of them, kept up to date in the background.
- A reader for HTML and plain text mails. Pictures from the web stay blocked until you click.
- Mark as read or unread, archive, delete into the server's trash.
- Write, reply and forward from any address, in Markdown with a preview, with sender names,
  signatures, aliases and recipient suggestions.
- Attachments in both directions. Programs and scripts you receive are only saved, never opened.
- Drafts that survive a crash and go to the server, a few seconds to take a sent mail back, and
  an outbox that never sends a mail twice by itself.
- Passwords in the Windows Credential Manager.

## Planned

- Outlook, Hotmail and Google sign-in.
- A start page that shows what matters today, decided by rules on your PC.
- Folders, rules per address and search.

## Sending from your own domain

So that your mails do not land in spam, the domain needs an SPF record, which names the servers
that may send for it, and DKIM, a signature your provider adds to every mail. Both are set in the
DNS of the domain, and your provider's help pages say which values to enter.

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
