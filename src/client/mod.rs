//! Shared HTTP client and configuration.
mod auth;
mod oauth;
pub use oauth::{PendingAuthorization, UserToken};
mod builder;
mod rate_limit;
mod request;
#[cfg(feature = "wow-retail")]
pub(crate) use request::decode_json;
mod response;
pub use response::ApiResponse;
mod retry;
pub use retry::RetryPolicy;
#[cfg(test)]
#[cfg(feature = "wow-retail")]
mod tests;
pub use rate_limit::RateLimiter;

use crate::{error::BlizzardAPIClientError, locale::Locale, region::Region};
pub use builder::BlizzardAPIClientBuilder;
#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
pub(crate) use request::ApiRequestHelper;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Authenticated Battle.net client. Clones share the connection pool, OAuth
/// token cache and request quota. Start with [Self::builder].
#[derive(Clone)]
pub struct BlizzardAPIClient {
    #[cfg(test)]
    mock_origin: Option<url::Url>,
    reqwest_client: reqwest::Client,
    region: Region,
    locale: Locale,
    client_id: String,
    client_secret: String,
    retry_policy: RetryPolicy,
    rate_limiter: RateLimiter,
    token: Arc<Mutex<Option<auth::Token>>>,
}

// Never format credentials, the HTTP client, or the shared token cache.
impl std::fmt::Debug for BlizzardAPIClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlizzardAPIClient")
            .field("region", &self.region)
            .field("locale", &self.locale)
            .finish_non_exhaustive()
    }
}

impl BlizzardAPIClient {
    #[cfg(feature = "wow-retail")]
    /// Access WoW endpoints with the same HTTP pool, credentials and rate limiter.
    pub fn world_of_warcraft(&self) -> crate::WorldOfWarcraftClient {
        crate::WorldOfWarcraftClient::get(self.clone())
    }

    /// Return the effective locale, including any regional default.
    pub fn locale(&self) -> Locale {
        self.locale
    }

    /// Return the configured API region.
    pub fn region(&self) -> Region {
        self.region
    }

    /// Configure credentials, regional defaults, timeouts and request limits.
    pub fn builder() -> BlizzardAPIClientBuilder {
        BlizzardAPIClientBuilder::new()
    }

    /// Create a client with explicit region and locale. See [Self::builder] for transport options.
    pub fn new(
        client_id: String,
        client_secret: String,
        region: Region,
        locale: Locale,
    ) -> Result<BlizzardAPIClient, BlizzardAPIClientError> {
        BlizzardAPIClientBuilder::new()
            .client_id(client_id)
            .client_secret(client_secret)
            .region(region)
            .locale(locale)
            .build()
    }
}

#[cfg(all(test, any(feature = "wow-classic", feature = "wow-forever")))]
mod edition_tests;
#[cfg(all(
    test,
    any(
        feature = "wow-retail",
        feature = "wow-classic",
        feature = "wow-forever"
    )
))]
mod fixtures;
