//! What is known about the large providers, so that an address is often all there is to type.

use super::{EmailAddress, Server, Tls};

/// Whose help text and login rules apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    /// IMAP has to be switched on at GMX first.
    Gmx,
    /// IMAP has to be switched on at Web.de first.
    WebDe,
    /// Gmail wants an app password until Google login exists.
    Gmail,
    /// Unknown: the server name is a guess that the user can correct.
    Other,
}

/// What to fill in for a typed address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Preset {
    /// A password or app password logs in there.
    Password {
        /// Which provider.
        provider: Provider,
        /// Its IMAP server.
        server: Server,
    },
    /// Outlook and Hotmail take no passwords, only Microsoft login, which comes later.
    NeedsMicrosoftLogin,
}

const GMX: &[&str] = &["gmx.de", "gmx.net", "gmx.at", "gmx.ch"];
const GMAIL: &[&str] = &["gmail.com", "googlemail.com"];
const MICROSOFT: &[&str] = &[
    "outlook.com",
    "outlook.de",
    "outlook.at",
    "hotmail.com",
    "hotmail.de",
    "live.com",
    "live.de",
    "msn.com",
];

/// The settings for `address`. The user name is the whole address everywhere.
#[must_use]
pub fn preset_for(address: &EmailAddress) -> Preset {
    let domain = address.domain();
    let (provider, host) = match domain {
        _ if MICROSOFT.contains(&domain) => return Preset::NeedsMicrosoftLogin,
        _ if GMX.contains(&domain) => (Provider::Gmx, "imap.gmx.net".to_owned()),
        "gmx.com" => (Provider::Gmx, "imap.gmx.com".to_owned()),
        "web.de" => (Provider::WebDe, "imap.web.de".to_owned()),
        _ if GMAIL.contains(&domain) => (Provider::Gmail, "imap.gmail.com".to_owned()),
        _ => (Provider::Other, format!("imap.{domain}")),
    };
    let server = Server {
        host,
        port: Tls::Direct.imap_port(),
        tls: Tls::Direct,
    };
    Preset::Password { provider, server }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(address: &str) -> Preset {
        preset_for(&EmailAddress::parse(address).unwrap())
    }

    #[test]
    fn known_providers_get_their_server() {
        for (address, expected, host) in [
            ("a@gmx.de", Provider::Gmx, "imap.gmx.net"),
            ("a@GMX.net", Provider::Gmx, "imap.gmx.net"),
            ("a@gmx.com", Provider::Gmx, "imap.gmx.com"),
            ("a@web.de", Provider::WebDe, "imap.web.de"),
            ("a@googlemail.com", Provider::Gmail, "imap.gmail.com"),
            (
                "a@my-domain.example",
                Provider::Other,
                "imap.my-domain.example",
            ),
        ] {
            let Preset::Password { provider, server } = of(address) else {
                panic!("{address}");
            };
            assert_eq!((provider, server.host.as_str()), (expected, host));
            assert_eq!((server.port, server.tls), (993, Tls::Direct));
        }
    }

    #[test]
    fn microsoft_addresses_cannot_use_a_password() {
        for address in ["a@outlook.com", "a@hotmail.de", "a@live.com"] {
            assert_eq!(of(address), Preset::NeedsMicrosoftLogin, "{address}");
        }
    }
}
