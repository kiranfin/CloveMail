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
    /// Outlook and Hotmail take no passwords, only the Microsoft login.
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

/// The servers of a mailbox at Microsoft, for receiving and for sending. Private addresses
/// send through another one than those of universities and companies.
#[must_use]
pub fn microsoft_servers(address: &EmailAddress) -> (Server, Server) {
    let server = |host: &str, port, tls| Server {
        host: host.to_owned(),
        port,
        tls,
    };
    let sending = if MICROSOFT.contains(&address.domain()) {
        "smtp-mail.outlook.com"
    } else {
        "smtp.office365.com"
    };
    (
        server("outlook.office365.com", 993, Tls::Direct),
        server(sending, 587, Tls::StartTls),
    )
}

/// Where the known providers take mail for sending, as their help pages say it. `None`
/// elsewhere: a guessed server must never be handed a password.
#[must_use]
pub fn sending_server(address: &EmailAddress) -> Option<Server> {
    let domain = address.domain();
    let (host, port, tls) = match domain {
        _ if GMX.contains(&domain) => ("mail.gmx.net", 587, Tls::StartTls),
        "web.de" => ("smtp.web.de", 587, Tls::StartTls),
        _ if GMAIL.contains(&domain) => ("smtp.gmail.com", 465, Tls::Direct),
        _ => return None,
    };
    Some(Server {
        host: host.to_owned(),
        port,
        tls,
    })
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
    fn only_known_providers_have_a_server_for_sending() {
        let sending = |address: &str| {
            let server = sending_server(&EmailAddress::parse(address).unwrap())?;
            Some((server.host, server.port, server.tls))
        };
        let gmx = ("mail.gmx.net".to_owned(), 587, Tls::StartTls);
        assert_eq!(sending("a@gmx.de"), Some(gmx));
        let web = ("smtp.web.de".to_owned(), 587, Tls::StartTls);
        assert_eq!(sending("a@web.de"), Some(web));
        let gmail = ("smtp.gmail.com".to_owned(), 465, Tls::Direct);
        assert_eq!(sending("a@gmail.com"), Some(gmail));
        assert_eq!(sending("a@my-domain.example"), None);
    }

    #[test]
    fn microsoft_mailboxes_send_through_the_server_of_their_kind() {
        let of = |address: &str| {
            let (receiving, sending) = microsoft_servers(&EmailAddress::parse(address).unwrap());
            assert_eq!(
                (receiving.host.as_str(), receiving.port),
                ("outlook.office365.com", 993)
            );
            assert_eq!((sending.port, sending.tls), (587, Tls::StartTls));
            sending.host
        };
        assert_eq!(of("a@hotmail.de"), "smtp-mail.outlook.com");
        assert_eq!(of("a@uni.example"), "smtp.office365.com");
    }

    #[test]
    fn microsoft_addresses_cannot_use_a_password() {
        for address in ["a@outlook.com", "a@hotmail.de", "a@live.com"] {
            assert_eq!(of(address), Preset::NeedsMicrosoftLogin, "{address}");
        }
    }
}
