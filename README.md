<img src="crates/clove-app/assets/app-icon/clove-mail.svg" width="96" alt="Clove Mail icon">

# Clove Mail

A fast, calm mail client for Windows 11, written in Rust with
[GPUI](https://www.gpui.rs/). No web view, no JavaScript, and no provider or cloud AI that reads
your mails.

**Early days.** Version 0.1.0 is the foundation: the window, the look and the tooling. On the way
to 0.2.0 you can add IMAP addresses with a password or app password, their mails are listed
in one inbox and can be read. Attachments, deleting and sending do not work yet.

## Planned

- One inbox for all your addresses: Gmail, Outlook, university or company, GMX, Web.de, your own
  domain.
- A start page that shows what matters today, decided by rules on your PC.
- Folders and rules per address.
- Remote images blocked until you click.
- Passwords in the Windows Credential Manager.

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
