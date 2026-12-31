//! What is said to the token address of a provider: a code or a refresh token goes in, tokens
//! come back. Over HTTPS only, without following redirects, with limits on time and size.
//! Nothing a provider answers reaches an error or the log.

use std::time::Duration;

use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, EndpointNotSet, EndpointSet, HttpRequest, HttpResponse,
    PkceCodeVerifier, RedirectUrl, RefreshToken, RequestTokenError, Scope, StandardRevocableToken,
    StandardTokenResponse, TokenResponse, TokenUrl,
    basic::{
        BasicErrorResponse, BasicErrorResponseType, BasicRevocationErrorResponse,
        BasicTokenIntrospectionResponse, BasicTokenType,
    },
    http,
};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig},
};

use super::{Provider, identity};
use crate::connect::provider as cryptography;

/// How long one request may take.
const PATIENCE: Duration = Duration::from_secs(30);
/// The largest answer that is read.
const LARGEST: u64 = 64 * 1024;
/// How long an access token lasts if the provider does not say.
const USUAL: Duration = Duration::from_secs(3600);

/// What a provider gave.
pub(super) struct Given {
    pub(super) access: SecretString,
    /// A new refresh token, if it sent one.
    pub(super) refresh: Option<SecretString>,
    pub(super) lasts: Duration,
    /// Who signed in, if it was said.
    pub(super) account: Option<String>,
}

/// What an answer holds beyond the tokens of OAuth.
#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Extra {
    #[serde(skip_serializing)]
    id_token: Option<String>,
}

// Written by hand, since the id token names a person.
impl std::fmt::Debug for Extra {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Extra")
    }
}

impl oauth2::ExtraTokenFields for Extra {}

type Answer = StandardTokenResponse<Extra, BasicTokenType>;

/// Why it gave nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Failure {
    /// The code or the refresh token is no longer good.
    Expired,
    Offline,
    Refused,
}

pub(super) type Client = oauth2::Client<
    BasicErrorResponse,
    Answer,
    BasicTokenIntrospectionResponse,
    StandardRevocableToken,
    BasicRevocationErrorResponse,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;

type Sent = Result<Answer, RequestTokenError<ureq::Error, BasicErrorResponse>>;

/// The app as the provider knows it. `None` if an address of the provider is none.
pub(super) fn client(provider: &Provider) -> Option<Client> {
    let client = oauth2::Client::new(ClientId::new(provider.client_id.clone()));
    Some(
        client
            .set_auth_uri(AuthUrl::new(provider.authorize.clone()).ok()?)
            .set_token_uri(TokenUrl::new(provider.token.clone()).ok()?),
    )
}

/// Trades the code of a login for tokens. Blocks.
pub(super) fn code(
    provider: &Provider,
    code: String,
    verifier: PkceCodeVerifier,
    redirect: String,
) -> Result<Given, Failure> {
    let redirect = RedirectUrl::new(redirect).map_err(|_| Failure::Refused)?;
    let client = client(provider).ok_or(Failure::Refused)?;
    let client = client.set_redirect_uri(redirect);
    let request = client
        .exchange_code(AuthorizationCode::new(code))
        .set_pkce_verifier(verifier);
    given(request.request(&send))
}

/// Trades a refresh token for a new access token. Blocks.
pub(super) fn renew(
    provider: &Provider,
    refresh: &SecretString,
    scopes: &[&str],
) -> Result<Given, Failure> {
    let client = client(provider).ok_or(Failure::Refused)?;
    let refresh = RefreshToken::new(refresh.expose_secret().to_owned());
    let request = client.exchange_refresh_token(&refresh);
    let scopes = scopes.iter().map(|s| Scope::new((*s).to_owned()));
    given(request.add_scopes(scopes).request(&send))
}

fn given(answer: Sent) -> Result<Given, Failure> {
    let answer = answer.map_err(|error| match error {
        RequestTokenError::ServerResponse(said)
            if *said.error() == BasicErrorResponseType::InvalidGrant =>
        {
            Failure::Expired
        }
        RequestTokenError::Request(_) => Failure::Offline,
        _ => Failure::Refused,
    })?;
    Ok(Given {
        access: answer.access_token().secret().clone().into(),
        refresh: answer.refresh_token().map(|t| t.secret().clone().into()),
        lasts: answer.expires_in().unwrap_or(USUAL),
        account: (answer.extra_fields().id_token.as_deref()).and_then(identity::address_of),
    })
}

fn agent() -> Agent {
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .unversioned_rustls_crypto_provider(cryptography())
        .build();
    Agent::config_builder()
        .tls_config(tls)
        // The fake provider of the tests speaks plain HTTP on this PC.
        .https_only(cfg!(not(test)))
        // A refusal is an answer to read, not a failed request.
        .http_status_as_error(false)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .timeout_global(Some(PATIENCE))
        .build()
        .into()
}

/// Sends one request of `oauth2` with our own HTTP client.
fn send(request: HttpRequest) -> Result<HttpResponse, ureq::Error> {
    let (parts, mut body) = agent().run(request)?.into_parts();
    let body = body.with_config().limit(LARGEST).read_to_vec()?;
    Ok(http::Response::from_parts(parts, body))
}
