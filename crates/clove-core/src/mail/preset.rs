//! What is known about the large providers, so that an address is often all there is to type.

use super::{AccountSettings, EmailAddress, Server, SignIn, Tls};

/// Whose servers, help text and login rules apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provider {
    /// IMAP has to be switched on at GMX first.
    Gmx,
    /// IMAP has to be switched on at Web.de first.
    WebDe,
    /// Gmail wants an app password until Google login exists.
    Gmail,
    /// Takes no passwords, only its own login.
    Microsoft,
    /// Apple wants an app password.
    ICloud,
    /// Wants an app password.
    Yahoo,
    /// Wants the password for mail programs, which is not the one of the customer account.
    TOnline,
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

/// A provider whose servers its help pages name.
struct Known {
    provider: Provider,
    domains: &'static [&'static str],
    imap: &'static str,
    /// `None` where no help page says it.
    smtp: Option<(&'static str, u16, Tls)>,
}

/// The first entry of a provider is the one for a domain of the user's own.
const KNOWN: &[Known] = &[
    Known {
        provider: Provider::Gmx,
        domains: &["gmx.de", "gmx.net", "gmx.at", "gmx.ch"],
        imap: "imap.gmx.net",
        smtp: Some(("mail.gmx.net", 587, Tls::StartTls)),
    },
    Known {
        provider: Provider::Gmx,
        domains: &["gmx.com"],
        imap: "imap.gmx.com",
        smtp: None,
    },
    Known {
        provider: Provider::WebDe,
        domains: &["web.de"],
        imap: "imap.web.de",
        smtp: Some(("smtp.web.de", 587, Tls::StartTls)),
    },
    Known {
        provider: Provider::Gmail,
        domains: &["gmail.com", "googlemail.com"],
        imap: "imap.gmail.com",
        smtp: Some(("smtp.gmail.com", 465, Tls::Direct)),
    },
    Known {
        provider: Provider::ICloud,
        domains: &["icloud.com", "me.com", "mac.com"],
        imap: "imap.mail.me.com",
        smtp: Some(("smtp.mail.me.com", 587, Tls::StartTls)),
    },
    Known {
        provider: Provider::Yahoo,
        domains: &["yahoo.com", "yahoo.de", "ymail.com"],
        imap: "imap.mail.yahoo.com",
        smtp: Some(("smtp.mail.yahoo.com", 465, Tls::Direct)),
    },
    Known {
        provider: Provider::TOnline,
        domains: &["t-online.de", "magenta.de"],
        imap: "secureimap.t-online.de",
        smtp: Some(("securesmtp.t-online.de", 465, Tls::Direct)),
    },
];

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

/// The provider that the domain of the address names.
fn of_domain(domain: &str) -> Option<&'static Known> {
    KNOWN.iter().find(|known| known.domains.contains(&domain))
}

/// The settings for `address`. The user name is the whole address everywhere.
#[must_use]
pub fn preset_for(address: &EmailAddress) -> Preset {
    let domain = address.domain();
    let provider = if MICROSOFT.contains(&domain) {
        Provider::Microsoft
    } else {
        of_domain(domain).map_or(Provider::Other, |known| known.provider)
    };
    preset_as(address, provider)
}

/// The settings for `address` at a provider the user picked, whatever its domain says.
#[must_use]
pub fn preset_as(address: &EmailAddress, provider: Provider) -> Preset {
    let host = match entry(address, provider) {
        _ if provider == Provider::Microsoft => return Preset::NeedsMicrosoftLogin,
        Some(known) => known.imap.to_owned(),
        None => format!("imap.{}", address.domain()),
    };
    let server = Server {
        host,
        port: Tls::Direct.imap_port(),
        tls: Tls::Direct,
    };
    Preset::Password { provider, server }
}

/// The entry of `provider` for this address: the one of its domain, else its first.
fn entry(address: &EmailAddress, provider: Provider) -> Option<&'static Known> {
    let own = of_domain(address.domain()).filter(|known| known.provider == provider);
    own.or_else(|| KNOWN.iter().find(|known| known.provider == provider))
}

/// The provider a saved account points at, by its login and its server.
#[must_use]
pub fn provider_of(settings: &AccountSettings) -> Provider {
    if settings.sign_in == SignIn::Microsoft {
        return Provider::Microsoft;
    }
    let host = &settings.server.host;
    let known = KNOWN
        .iter()
        .find(|known| known.imap.eq_ignore_ascii_case(host));
    known.map_or(Provider::Other, |known| known.provider)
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
    of_domain(address.domain()).and_then(smtp)
}

/// The sending server at a provider the user picked.
#[must_use]
pub fn sending_server_as(address: &EmailAddress, provider: Provider) -> Option<Server> {
    entry(address, provider).and_then(smtp)
}

fn smtp(known: &Known) -> Option<Server> {
    let (host, port, tls) = known.smtp?;
    Some(Server {
        host: host.to_owned(),
        port,
        tls,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mail::{AddressColor, AddressSymbol};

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
    fn every_provider_brings_the_servers_of_its_help_page() {
        use Provider::{ICloud, TOnline, Yahoo};

        for (domain, provider, imap, smtp, port, tls) in [
            (
                "icloud.com",
                ICloud,
                "imap.mail.me.com",
                "smtp.mail.me.com",
                587,
                Tls::StartTls,
            ),
            (
                "mac.com",
                ICloud,
                "imap.mail.me.com",
                "smtp.mail.me.com",
                587,
                Tls::StartTls,
            ),
            (
                "yahoo.de",
                Yahoo,
                "imap.mail.yahoo.com",
                "smtp.mail.yahoo.com",
                465,
                Tls::Direct,
            ),
            (
                "magenta.de",
                TOnline,
                "secureimap.t-online.de",
                "securesmtp.t-online.de",
                465,
                Tls::Direct,
            ),
        ] {
            let address = EmailAddress::parse(&format!("a@{domain}")).unwrap();
            let Preset::Password {
                provider: found,
                server,
            } = preset_for(&address)
            else {
                panic!("{domain}");
            };
            assert_eq!((found, server.host.as_str()), (provider, imap), "{domain}");
            let sending = sending_server(&address).unwrap();
            assert_eq!(
                (sending.host.as_str(), sending.port, sending.tls),
                (smtp, port, tls),
                "{domain}"
            );
        }
    }

    #[test]
    fn a_picked_provider_serves_a_domain_of_the_users_own() {
        let own = EmailAddress::parse("a@my-domain.example").unwrap();
        let server = |provider| match preset_as(&own, provider) {
            Preset::Password { server, .. } => server.host,
            Preset::NeedsMicrosoftLogin => "Microsoft".to_owned(),
        };
        let sending = |provider| sending_server_as(&own, provider).map(|server| server.host);

        assert_eq!(server(Provider::Gmail), "imap.gmail.com");
        assert_eq!(sending(Provider::Gmail).as_deref(), Some("smtp.gmail.com"));
        assert_eq!(server(Provider::Gmx), "imap.gmx.net");
        assert_eq!(server(Provider::Microsoft), "Microsoft");
        assert_eq!(server(Provider::Other), "imap.my-domain.example");
        assert_eq!(sending(Provider::Other), None);
    }

    #[test]
    fn a_saved_account_says_which_provider_it_is_with() {
        let mut saved = AccountSettings {
            address: EmailAddress::parse("a@my-domain.example").unwrap(),
            name: String::new(),
            color: AddressColor::default(),
            symbol: AddressSymbol::default(),
            server: Server {
                host: "IMAP.gmail.com".to_owned(),
                port: 993,
                tls: Tls::Direct,
            },
            user: "a@my-domain.example".to_owned(),
            sign_in: SignIn::Password,
        };
        assert_eq!(provider_of(&saved), Provider::Gmail);
        saved.server.host = "mail.my-domain.example".to_owned();
        assert_eq!(provider_of(&saved), Provider::Other);
        saved.sign_in = SignIn::Microsoft;
        assert_eq!(provider_of(&saved), Provider::Microsoft);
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
