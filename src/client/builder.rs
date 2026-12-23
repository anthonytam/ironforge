use super::{BlizzardAPIClient, BlizzardAPIClientError, Locale, Region};
use super::{RateLimiter, RetryPolicy};
use std::{sync::Arc, time::Duration};
use tokio::sync::Mutex;
use tracing::info;

/// Configure an authenticated client. The default region is US. Omitting the
/// locale selects the region default. No token is fetched until a request is made.
pub struct BlizzardAPIClientBuilder {
    retry_policy: RetryPolicy,
    rate_limiter: RateLimiter,
    client_id: Option<String>,
    client_secret: Option<String>,
    region: Option<Region>,
    locale: Option<Locale>,
    timeout: Option<Duration>,
    user_agent: Option<String>,
    connection_pool_size: Option<usize>,
}

impl Default for BlizzardAPIClientBuilder {
    fn default() -> Self {
        Self {
            retry_policy: RetryPolicy::default(),
            rate_limiter: RateLimiter::default(),
            client_id: None,
            client_secret: None,
            region: Some(Region::US),
            locale: None,
            timeout: Some(Duration::from_secs(30)),
            user_agent: Some(concat!("ironforge/", env!("CARGO_PKG_VERSION")).to_string()),
            connection_pool_size: Some(10),
        }
    }
}

impl BlizzardAPIClientBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Opt in to bounded retries for authenticated API GETs.
    pub fn retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = policy;
        self
    }

    /// Share an application quota with other clients in this process.
    pub fn rate_limiter(mut self, limiter: RateLimiter) -> Self {
        self.rate_limiter = limiter;
        self
    }

    pub fn client_id(mut self, client_id: impl Into<String>) -> Self {
        self.client_id = Some(client_id.into());
        self
    }

    pub fn client_secret(mut self, client_secret: impl Into<String>) -> Self {
        self.client_secret = Some(client_secret.into());
        self
    }

    pub fn region(mut self, region: Region) -> Self {
        self.region = Some(region);
        self
    }

    pub fn locale(mut self, locale: Locale) -> Self {
        self.locale = Some(locale);
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = Some(user_agent.into());
        self
    }

    pub fn connection_pool_size(mut self, pool_size: usize) -> Self {
        self.connection_pool_size = Some(pool_size);
        self
    }

    /// Build the client without contacting Blizzard.
    ///
    /// # Errors
    /// Returns a configuration error for missing credentials or a client
    /// initialization error when the HTTP client cannot be configured.
    pub fn build(self) -> Result<BlizzardAPIClient, BlizzardAPIClientError> {
        let client_id = self.client_id.ok_or_else(|| {
            BlizzardAPIClientError::ConfigurationError("Client ID is required".to_string())
        })?;

        let client_secret = self.client_secret.ok_or_else(|| {
            BlizzardAPIClientError::ConfigurationError("Client secret is required".to_string())
        })?;

        let region = self.region.ok_or_else(|| {
            BlizzardAPIClientError::ConfigurationError("Region is required".to_string())
        })?;

        let locale = self.locale.unwrap_or_else(|| region.default_locale());

        let mut client_builder =
            reqwest::ClientBuilder::new().redirect(reqwest::redirect::Policy::none());

        if let Some(timeout) = self.timeout {
            client_builder = client_builder.timeout(timeout);
        }

        if let Some(user_agent) = self.user_agent {
            client_builder = client_builder.user_agent(user_agent);
        }

        if let Some(pool_size) = self.connection_pool_size {
            client_builder = client_builder.pool_max_idle_per_host(pool_size);
        }

        let reqwest_client = client_builder.build().map_err(|_| {
            BlizzardAPIClientError::ClientInitializationError(
                "Invalid HTTP client configuration".into(),
            )
        })?;

        info!(
            "Blizzard API client initialized for region: {:?}, locale: {:?}",
            region, locale
        );

        Ok(BlizzardAPIClient {
            #[cfg(test)]
            mock_origin: None,
            reqwest_client,
            region,
            locale,
            client_id,
            client_secret,
            retry_policy: self.retry_policy,
            rate_limiter: self.rate_limiter,
            token: Arc::new(Mutex::new(None)),
        })
    }
}
#[cfg(test)]
mod tests {
    use dotenvy::dotenv;
    use std::env;
    use tokio;

    use crate::world_of_warcraft::WorldOfWarcraftClient;

    use super::*;

    #[tokio::test]
    #[ignore = "live Blizzard API, requires credentials"]
    async fn fetch_achievements() {
        dotenv().ok();

        let blizzard_client = BlizzardAPIClient::builder()
            .client_id(env::var("BLIZZARD_CLIENT_ID").expect("BLIZZARD_CLIENT_ID is not set."))
            .client_secret(
                env::var("BLIZZARD_CLIENT_SECRET").expect("BLIZZARD_CLIENT_SECRET is not set."),
            )
            .region(Region::US)
            .locale(Locale::en_US)
            .timeout(Duration::from_secs(60))
            .user_agent(concat!("ironforge-test/", env!("CARGO_PKG_VERSION")))
            .connection_pool_size(20)
            .build()
            .expect("Failed to create BlizzardAPIClient");

        let wow_client = WorldOfWarcraftClient::get(blizzard_client);
        let index = wow_client
            .achievements()
            .index()
            .await
            .expect("achievement index");
        assert!(!index.achievements.is_empty());
    }

    #[test]
    fn test_builder_defaults() {
        let builder = BlizzardAPIClientBuilder::new();
        assert_eq!(builder.region, Some(Region::US));
        assert_eq!(builder.locale, None);
        assert_eq!(builder.timeout, Some(Duration::from_secs(30)));
        assert_eq!(
            builder.user_agent,
            Some(format!("ironforge/{}", env!("CARGO_PKG_VERSION")))
        );
        assert_eq!(builder.connection_pool_size, Some(10));
    }

    #[test]
    fn test_builder_validation() {
        let result = BlizzardAPIClientBuilder::new().build();
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            BlizzardAPIClientError::ConfigurationError(_)
        ));

        let result = BlizzardAPIClientBuilder::new()
            .client_id("test_id")
            .client_secret("test_secret")
            .region(Region::US)
            .locale(Locale::en_US)
            .build();
        assert!(result.is_ok());
    }
}
