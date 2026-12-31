//! Opens a secured IMAP connection and logs in. Nothing is ever said about the user before
//! the line is encrypted and the server has proven who it is.

use std::{io, sync::Arc, time::Duration};

use async_imap::{Authenticator, Client, error::Error as ImapError, imap_proto};
use clove_core::mail::{AccountError, AccountSettings, Server, Tls};
use lettre::transport::smtp::client::TlsParameters;
use rustls::{
    ClientConfig,
    crypto::{CryptoProvider, ring},
    pki_types::ServerName,
};
use rustls_platform_verifier::BuilderVerifierExt;
use secrecy::ExposeSecret;
use tokio::{net::TcpStream, runtime, sync::OwnedSemaphorePermit, time};
use tokio_rustls::{TlsConnector, client::TlsStream};

use crate::{
    ConnectError, Proof,
    imap::Abilities,
    proof::{Secret, xoauth2},
};

/// How long connecting and logging in, or logging out, may take.
const PATIENCE: Duration = Duration::from_secs(30);

type Secured = TlsStream<TcpStream>;

/// Makes connections, all with the same rules about certificates.
pub struct Connector {
    tls: TlsConnector,
    patience: Duration,
    /// The root of the test certificate, trusted on top of what Windows trusts.
    #[cfg(test)]
    pub(crate) extra_root: Option<rustls::pki_types::CertificateDer<'static>>,
}

/// A connection that is logged in.
pub struct Session {
    pub(crate) imap: async_imap::Session<Secured>,
    pub(crate) patience: Duration,
    /// What the server said it can do, once it was asked.
    pub(crate) abilities: Option<Abilities>,
    /// Its place among the connections of its account, given back when it is dropped.
    pub(crate) slot: Option<OwnedSemaphorePermit>,
}

impl Connector {
    /// Trusts what Windows trusts.
    ///
    /// # Errors
    ///
    /// If Windows cannot check certificates.
    pub fn new() -> Result<Self, ConnectError> {
        let config = builder()?
            .with_platform_verifier()
            .map_err(|_| ConnectError::Tls)?
            .with_no_client_auth();
        Ok(Self::with(config, PATIENCE))
    }

    pub(crate) fn with(config: ClientConfig, patience: Duration) -> Self {
        Self {
            tls: TlsConnector::from(Arc::new(config)),
            patience,
            #[cfg(test)]
            extra_root: None,
        }
    }

    pub(crate) fn patience(&self) -> Duration {
        self.patience
    }

    /// The TLS settings for sending, with the same trust as for receiving.
    // Only the tests need the connector for it, to trust their certificate too.
    #[cfg_attr(not(test), allow(clippy::unused_self))]
    pub(crate) fn sending_tls(&self, host: &str) -> Result<TlsParameters, ConnectError> {
        let settings = TlsParameters::builder(host.to_owned());
        #[cfg(test)]
        let settings = match &self.extra_root {
            Some(root) => {
                let root = lettre::transport::smtp::client::Certificate::from_der(root.to_vec());
                settings.add_root_certificate(root.map_err(|_| ConnectError::Tls)?)
            }
            None => settings,
        };
        settings.build_rustls().map_err(|_| ConnectError::Tls)
    }

    /// Logs in and out again, to see that an account works. Blocks until then, so it is
    /// for a thread that may wait.
    ///
    /// # Errors
    ///
    /// Says which step failed, see [`ConnectError`].
    pub fn check(&self, account: &AccountSettings, proof: &Proof) -> Result<(), ConnectError> {
        let runtime = runtime::Builder::new_current_thread().enable_all().build();
        let runtime = runtime.map_err(|error| ConnectError::Unreachable(error.kind()))?;
        runtime.block_on(async {
            let session = self.connect(account, proof).await?;
            // The login is what was asked about; how the goodbye goes changes nothing.
            if let Err(error) = session.logout().await {
                tracing::info!(%error, "no goodbye from the server");
            }
            Ok(())
        })
    }

    /// Connects to the server of an account and logs in.
    ///
    /// # Errors
    ///
    /// Says which step failed, see [`ConnectError`].
    pub async fn connect(
        &self,
        account: &AccountSettings,
        proof: &Proof,
    ) -> Result<Session, ConnectError> {
        account.check().map_err(ConnectError::Settings)?;
        let attempt = async {
            // First, so that no server waits while a token is renewed.
            let secret = proof.secret().await?;
            let client = self.open(&account.server).await?;
            log_in(client, &account.user, secret).await
        };
        let imap = time::timeout(self.patience, attempt)
            .await
            .map_err(|_| ConnectError::Timeout)??;
        Ok(Session {
            imap,
            patience: self.patience,
            abilities: None,
            slot: None,
        })
    }

    /// A secured connection that the server has greeted, ready for the login.
    async fn open(&self, server: &Server) -> Result<Client<Secured>, ConnectError> {
        let tcp = TcpStream::connect((server.host.as_str(), server.port))
            .await
            .map_err(|error| ConnectError::Unreachable(error.kind()))?;
        match server.tls {
            Tls::Direct => {
                let mut client = Client::new(self.secure(tcp, &server.host).await?);
                greeting(&mut client, ConnectError::Refused).await?;
                Ok(client)
            }
            Tls::StartTls => {
                let tcp = ask_for_tls(tcp).await?;
                Ok(Client::new(self.secure(tcp, &server.host).await?))
            }
        }
    }

    async fn secure(&self, tcp: TcpStream, host: &str) -> Result<Secured, ConnectError> {
        let name = ServerName::try_from(host.to_owned())
            .map_err(|_| ConnectError::Settings(AccountError::Host))?;
        let secured = self.tls.connect(name, tcp).await;
        secured.map_err(|error| handshake_failure(&error))
    }
}

impl Session {
    /// How many mails the inbox holds. Looks only, nothing is marked as read.
    ///
    /// # Errors
    ///
    /// If the server does not say.
    pub async fn inbox_size(&mut self) -> Result<u32, ConnectError> {
        let look = time::timeout(self.patience, self.imap.examine("INBOX"));
        let inbox = look.await.map_err(|_| ConnectError::Timeout)?;
        inbox
            .map(|inbox| inbox.exists)
            .map_err(|error| failure(&error))
    }

    /// Says goodbye to the server.
    ///
    /// # Errors
    ///
    /// If it does not answer.
    pub async fn logout(mut self) -> Result<(), ConnectError> {
        let goodbye = time::timeout(self.patience, self.imap.logout());
        let answer = goodbye.await.map_err(|_| ConnectError::Timeout)?;
        answer.map_err(|error| failure(&error))
    }
}

/// The one answer XOAUTH2 has. A server that says no sends its reason as a second question,
/// and only says its no after an empty answer to that.
struct Xoauth2(Option<String>);

impl Authenticator for Xoauth2 {
    type Response = String;

    fn process(&mut self, _: &[u8]) -> String {
        self.0.take().unwrap_or_default()
    }
}

async fn log_in(
    client: Client<Secured>,
    user: &str,
    secret: Secret,
) -> Result<async_imap::Session<Secured>, ConnectError> {
    let answer = match secret {
        Secret::Password(password) => client.login(user, password.expose_secret()).await,
        Secret::Token(token) => {
            let message = Xoauth2(Some(xoauth2(user, &token)));
            client.authenticate("XOAUTH2", message).await
        }
    };
    answer.map_err(|(error, _)| failure(&error))
}

/// The cryptography under TLS.
// `rustls` calls `ring` deprecated because it lacks the post quantum key exchange. Its other
// provider, `aws-lc-rs`, needs more build tools.
#[allow(deprecated)]
pub(crate) fn provider() -> Arc<CryptoProvider> {
    Arc::new(ring::default_provider())
}

/// The TLS settings without the part that says whom to trust.
pub(crate) fn builder()
-> Result<rustls::ConfigBuilder<ClientConfig, rustls::WantsVerifier>, ConnectError> {
    ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|_| ConnectError::Tls)
}

/// Reads the first line of a server and takes only a plain welcome. `PREAUTH` is refused too:
/// it would skip both the login and `STARTTLS`. `nonsense` is what a line means that is no IMAP.
async fn greeting<T>(client: &mut Client<T>, nonsense: ConnectError) -> Result<(), ConnectError>
where
    T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::fmt::Debug + Send,
{
    let line = client.read_response().await;
    let line = line.map_err(|error| match error.kind() {
        // What the parser of the library gives up with.
        io::ErrorKind::Other => nonsense,
        _ => ConnectError::Lost,
    })?;
    let line = line.ok_or(ConnectError::Lost)?;
    match line.parsed() {
        imap_proto::Response::Data {
            status: imap_proto::Status::Ok,
            ..
        } => Ok(()),
        _ => Err(ConnectError::Refused),
    }
}

/// Asks on the open line to encrypt it. Whatever the server sent beyond its yes is dropped
/// with the client, so nothing slipped in before the encryption is ever read.
async fn ask_for_tls(tcp: TcpStream) -> Result<TcpStream, ConnectError> {
    let mut plain = Client::new(tcp);
    // A page in place of a greeting, as a hotel network answers, is no secured line.
    greeting(&mut plain, ConnectError::Tls).await?;
    let asked = plain.run_command_and_check_ok("STARTTLS", None).await;
    asked.map_err(|error| match error {
        ImapError::No(_) | ImapError::Bad(_) => ConnectError::NoStartTls,
        other => failure(&other),
    })?;
    Ok(plain.into_inner())
}

/// What an IMAP error means. Its text is what the server said and is dropped here.
pub(crate) fn failure(error: &ImapError) -> ConnectError {
    match error {
        // `Validate`: a password with a line break cannot even be sent.
        ImapError::No(said) if says_full(said) => ConnectError::Full,
        ImapError::No(_) | ImapError::Validate(_) => ConnectError::Rejected,
        ImapError::Bad(_) | ImapError::Parse(_) => ConnectError::Refused,
        _ => ConnectError::Lost,
    }
}

/// Whether a no of the server is for lack of room, which it says with a code of its own.
pub(crate) fn says_full(said: &str) -> bool {
    said.to_ascii_uppercase().contains("[OVERQUOTA]") || said.contains("OverQuota")
}

fn handshake_failure(error: &io::Error) -> ConnectError {
    let cause = error
        .get_ref()
        .and_then(|e| e.downcast_ref::<rustls::Error>());
    match cause {
        Some(rustls::Error::InvalidCertificate(_)) => ConnectError::Certificate,
        Some(_) => ConnectError::Tls,
        None => ConnectError::Lost,
    }
}

#[cfg(test)]
mod tests;
