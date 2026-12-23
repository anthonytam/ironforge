//! Shared HTTP client and configuration.
mod auth;
mod builder;
mod rate_limit;
mod request;
mod response;
pub use response::{ApiResponse, ConditionalResponse, Validators};
#[cfg(test)]
mod tests;
pub use rate_limit::RateLimiter;

use crate::{error::BlizzardAPIClientError, locale::Locale, region::Region};
pub use builder::BlizzardAPIClientBuilder;
pub use request::ApiRequestHelper;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone, Debug)]
pub struct BlizzardAPIClient {
    #[cfg(test)]
    mock_origin: Option<url::Url>,
    reqwest_client: reqwest::Client,
    region: Region,
    locale: Locale,
    client_id: String,
    client_secret: String,
    rate_limiter: RateLimiter,
    token: Arc<Mutex<Option<auth::Token>>>,
}

impl BlizzardAPIClient {
    pub fn locale(&self) -> Locale {
        self.locale
    }

    pub fn region(&self) -> Region {
        self.region
    }

    pub fn builder() -> BlizzardAPIClientBuilder {
        BlizzardAPIClientBuilder::new()
    }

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
