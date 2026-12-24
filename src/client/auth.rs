use super::{BlizzardAPIClient, BlizzardAPIClientError, Region};
use crate::types::BlizzardAccessTokenResponse;
use std::time::{Duration, Instant};
use tracing::{info, instrument};
use url::Url;

pub(super) struct Token {
    value: String,
    expires: Instant,
}

impl BlizzardAPIClient {
    #[instrument(skip(self), level = "debug")]
    async fn get_new_access_token(&self) -> Result<Token, BlizzardAPIClientError> {
        let response = self
            .reqwest_client
            .post(self.get_token_url())
            .form(&[("grant_type", "client_credentials")])
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .send()
            .await;
        let response = super::request::checked(response, crate::error::Endpoint::OAuth)?;
        let token = response
            .json::<BlizzardAccessTokenResponse>()
            .await
            .map_err(|_| {
                BlizzardAPIClientError::AccessTokenDeserializationError(
                    "Invalid OAuth response".into(),
                )
            })?;
        let expires = Instant::now()
            .checked_add(Duration::from_secs(token.expires_in))
            .ok_or_else(|| {
                BlizzardAPIClientError::AccessTokenExpiredError(
                    "Token expiration time overflow".into(),
                )
            })?;
        info!("Access token refreshed");
        Ok(Token {
            value: token.access_token,
            expires,
        })
    }

    // Only hold this guard across OAuth, never across a game data request.
    // A cancelled refresh drops the guard and lets the next waiter retry.
    pub(super) async fn access_token(&self) -> Result<String, BlizzardAPIClientError> {
        let mut cached = self.token.lock().await;
        if let Some(token) = cached.as_ref()
            && token.expires.saturating_duration_since(Instant::now()) > Duration::from_secs(30)
        {
            return Ok(token.value.clone());
        }
        let token = self.get_new_access_token().await?;
        let value = token.value.clone();
        *cached = Some(token);
        Ok(value)
    }

    // A late 401 must not evict another request's fresh token.
    pub(super) async fn invalidate_token(&self, rejected: &str) {
        let mut cached = self.token.lock().await;
        if cached.as_ref().is_some_and(|token| token.value == rejected) {
            *cached = None;
        }
    }

    pub(super) fn get_token_url(&self) -> Url {
        #[cfg(test)]
        if let Some(origin) = &self.mock_origin {
            return origin.join("/token").unwrap();
        }
        let token_url = match self.region {
            Region::US | Region::EU | Region::KR | Region::TW => {
                "https://oauth.battle.net/token".to_string()
            }
            Region::CN => "https://oauth.battlenet.com.cn/token".to_string(),
        };

        Url::parse(&token_url).expect("Invalid token URL")
    }
}
