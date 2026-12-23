use super::{BlizzardAPIClient, BlizzardAPIClientError, Region};
use crate::types::BlizzardAccessTokenResponse;
use std::time::{Duration, Instant};
use tracing::{debug, error, info, instrument, warn};
use url::Url;

#[derive(Debug)]
pub(super) struct Token {
    value: String,
    expires: Instant,
}

impl BlizzardAPIClient {
    #[instrument(skip(self), level = "debug")]
    async fn get_new_access_token(&self) -> Result<Token, BlizzardAPIClientError> {
        let token_url = self.get_token_url();
        debug!("Fetching new access token from: {}", token_url);

        let new_token_response = self
            .reqwest_client
            .post(token_url.as_str())
            .form(&[("grant_type", "client_credentials")])
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .send()
            .await;

        match new_token_response {
            Ok(response) => {
                let status = response.status();
                debug!("Token endpoint response status: {}", status);

                if !response.status().is_success() {
                    let status = response.status().as_u16();
                    let error_text = response
                        .text()
                        .await
                        .unwrap_or_else(|_| "Unknown error".to_string());

                    error!("Token fetch failed with status {}: {}", status, error_text);

                    return match status {
                        401 => Err(BlizzardAPIClientError::AuthenticationError(format!(
                            "Invalid client credentials for token endpoint: {error_text}"
                        ))),
                        429 => Err(BlizzardAPIClientError::RateLimitError(format!(
                            "Rate limited when fetching access token: {error_text}"
                        ))),
                        503 => Err(BlizzardAPIClientError::ServiceUnavailableError(format!(
                            "Blizzard OAuth service unavailable: {error_text}"
                        ))),
                        _ => Err(BlizzardAPIClientError::HttpRequestError {
                            status,
                            message: error_text,
                            endpoint: token_url.to_string(),
                        }),
                    };
                }

                match response.json::<BlizzardAccessTokenResponse>().await {
                    Ok(blizzard_access_token_response) => {
                        debug!(
                            "Successfully parsed access token response, expires in {} seconds",
                            blizzard_access_token_response.expires_in
                        );

                        let expires = Instant::now()
                            .checked_add(Duration::from_secs(
                                blizzard_access_token_response.expires_in,
                            ))
                            .ok_or_else(|| {
                                BlizzardAPIClientError::AccessTokenExpiredError(
                                    "Token expiration time overflow".to_string(),
                                )
                            })?;

                        info!("Access token refreshed successfully");
                        Ok(Token {
                            value: blizzard_access_token_response.access_token,
                            expires,
                        })
                    }
                    Err(e) => {
                        error!("Failed to parse access token response: {}", e);
                        Err(BlizzardAPIClientError::AccessTokenDeserializationError(
                            format!("Failed to parse access token response: {e}"),
                        ))
                    }
                }
            }
            Err(e) => {
                if e.is_timeout() {
                    warn!("Timeout while fetching access token from {}", token_url);
                    Err(BlizzardAPIClientError::RequestTimeoutError(format!(
                        "Timeout while fetching access token from {token_url}"
                    )))
                } else if e.is_connect() {
                    error!("Network error while connecting to token endpoint: {}", e);
                    Err(BlizzardAPIClientError::NetworkError(format!(
                        "Network error while connecting to token endpoint: {e}"
                    )))
                } else {
                    error!("Failed to fetch access token from {}: {}", token_url, e);
                    Err(BlizzardAPIClientError::AccessTokenFetchError(format!(
                        "Failed to fetch access token from {token_url}: {e}"
                    )))
                }
            }
        }
    }

    // Only hold this guard across OAuth, never across a game data request.
    // A cancelled refresh drops the guard and lets the next waiter retry.
    pub(super) async fn access_token(&self) -> Result<String, BlizzardAPIClientError> {
        let mut cached = self.token.lock().await;
        if let Some(token) = cached.as_ref() {
            if token.expires.saturating_duration_since(Instant::now()) > Duration::from_secs(30) {
                return Ok(token.value.clone());
            }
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

    fn get_token_url(&self) -> Url {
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
