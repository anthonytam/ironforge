//! Server-side Battle.net authorization code flow for WoW account data.
use super::{BlizzardAPIClient, request::checked};
use crate::{Endpoint, Error, Result};
use serde::Deserialize;
use std::{
    fmt,
    time::{Duration, Instant},
};
use url::Url;

const SCOPE: &str = "wow.profile";

/// A single consent request. Keep this server-side in the initiating user's
/// session until the callback. Discard abandoned or denied requests.
pub struct PendingAuthorization {
    client: BlizzardAPIClient,
    redirect: String,
    state: String,
}

/// A user grant with the WoW profile scope. Store it separately for each user.
/// After expiry or revocation, obtain a new grant.
pub struct UserToken {
    value: String,
    expires: Instant,
}

impl fmt::Debug for UserToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserToken").finish_non_exhaustive()
    }
}

impl fmt::Debug for PendingAuthorization {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingAuthorization")
            .finish_non_exhaustive()
    }
}

impl BlizzardAPIClient {
    /// Start consent for `wow.profile`. Supply your registered HTTPS callback
    /// from trusted configuration. Bind the result to the current session.
    ///
    /// ```no_run
    /// # async fn callback(client: &ironforge::BlizzardAPIClient, state: &str, code: &str) -> ironforge::Result<()> {
    /// let pending = client.wow_authorization("https://example.org/callback")?;
    /// let redirect = pending.authorization_url();
    /// // Save pending in this session and redirect the browser to redirect.
    /// // At callback, take pending from the same session and read state and code.
    /// let token = pending.exchange(state, code).await?;
    /// # Ok(()) }
    /// ```
    pub fn wow_authorization(&self, redirect: &str) -> Result<PendingAuthorization> {
        if !Url::parse(redirect).is_ok_and(|url| {
            url.scheme() == "https"
                && url.has_host()
                && url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none()
        }) {
            return Err(Error::ConfigurationError(
                "Expected an HTTPS redirect URI without credentials or fragment".into(),
            ));
        }
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| {
            Error::ClientInitializationError("Unable to generate OAuth state".into())
        })?;
        use std::fmt::Write;
        let mut state = String::with_capacity(64);
        for byte in bytes {
            write!(state, "{byte:02x}").unwrap();
        }
        Ok(PendingAuthorization {
            client: self.clone(),
            redirect: redirect.into(),
            state,
        })
    }
}

#[derive(Deserialize)]
struct Grant {
    access_token: String,
    token_type: String,
    scope: String,
    expires_in: u64,
}

impl PendingAuthorization {
    /// Redirect the browser here. The URL contains state and should stay out of logs.
    pub fn authorization_url(&self) -> Url {
        let mut url = self.client.get_token_url();
        url.set_path("/authorize");
        url.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", &self.client.client_id)
            .append_pair("redirect_uri", &self.redirect)
            .append_pair("scope", SCOPE)
            .append_pair("state", &self.state);
        url
    }

    /// Consume the session's pending request, verify the returned state and
    /// exchange the single-use code. Pass the decoded callback parameters.
    pub async fn exchange(self, state: &str, code: &str) -> Result<UserToken> {
        if state != self.state || code.trim().is_empty() {
            return Err(Error::AccessTokenFetchError(
                "Invalid authorization callback".into(),
            ));
        }
        let start = Instant::now();
        let response = self
            .client
            .reqwest_client
            .post(self.client.get_token_url())
            .basic_auth(&self.client.client_id, Some(&self.client.client_secret))
            .form(&[
                ("grant_type", "authorization_code"),
                ("redirect_uri", self.redirect.as_str()),
                ("code", code),
            ])
            .send()
            .await;
        let grant = checked(response, Endpoint::OAuth)?
            .json::<Grant>()
            .await
            .map_err(|_| {
                Error::AccessTokenDeserializationError("Invalid authorization response".into())
            })?;
        if !grant.token_type.eq_ignore_ascii_case("bearer") {
            return Err(Error::AccessTokenFetchError(
                "Expected a bearer grant".into(),
            ));
        }
        UserToken::new(
            grant.access_token,
            &grant.scope,
            Duration::from_secs(grant.expires_in).saturating_sub(start.elapsed()),
        )
    }
}

impl UserToken {
    /// Import a trusted grant using its actual space-separated scopes and
    /// remaining lifetime. The API server verifies the token on each request.
    pub fn new(value: impl Into<String>, scopes: &str, remaining: Duration) -> Result<Self> {
        if !scopes.split_ascii_whitespace().any(|s| s == SCOPE) {
            return Err(Error::AccessTokenFetchError(
                "Missing wow.profile scope".into(),
            ));
        }
        let value = value.into();
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_graphic()) || remaining.is_zero() {
            return Err(Error::AccessTokenExpiredError("Invalid user grant".into()));
        }
        let expires = Instant::now()
            .checked_add(remaining)
            .ok_or_else(|| Error::AccessTokenExpiredError("Invalid token lifetime".into()))?;
        Ok(Self { value, expires })
    }

    /// Remaining lifetime, or zero after expiry.
    pub fn remaining(&self) -> Duration {
        self.expires.saturating_duration_since(Instant::now())
    }

    /// Access the secret for secure storage. Never log this value.
    pub fn secret(&self) -> &str {
        &self.value
    }
}
