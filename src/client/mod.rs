//! Shared HTTP client and configuration.
mod auth;
mod builder;
mod request;

use crate::{error::BlizzardAPIClientError, locale::Locale, region::Region};
pub use builder::BlizzardAPIClientBuilder;
pub use request::ApiRequestHelper;
use std::{sync::Arc, time::SystemTime};
use tokio::sync::{Mutex, RwLock};
type TokenRefreshReceiver = tokio::sync::oneshot::Receiver<Result<(), BlizzardAPIClientError>>;
#[derive(Clone, Debug)]
pub struct BlizzardAPIClient {
    reqwest_client: reqwest::Client,
    region: Region,
    locale: Locale,
    client_id: String,
    client_secret: String,
    access_token: Arc<RwLock<Option<String>>>,
    token_expiration: Arc<RwLock<SystemTime>>,
    refresh_in_progress: Arc<Mutex<Option<TokenRefreshReceiver>>>,
}

impl BlizzardAPIClient {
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
