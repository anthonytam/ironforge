use super::{BlizzardAPIClient, BlizzardAPIClientError, Region};
use crate::types::BlizzardAccessTokenResponse;
use std::time::{Duration, SystemTime};
use tracing::{debug, error, info, instrument, warn};
use url::Url;

impl BlizzardAPIClient {
    #[instrument(skip(self), level = "debug")]
    async fn get_new_access_token(&self) -> Result<bool, BlizzardAPIClientError> {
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

                        *self.access_token.write().await =
                            Some(blizzard_access_token_response.access_token);
                        *self.token_expiration.write().await = SystemTime::now()
                            .checked_add(Duration::from_secs(
                                blizzard_access_token_response.expires_in,
                            ))
                            .ok_or_else(|| {
                                BlizzardAPIClientError::AccessTokenExpiredError(
                                    "Token expiration time overflow".to_string(),
                                )
                            })?;

                        info!("Access token refreshed successfully");
                        Ok(true)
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

    async fn is_access_token_valid(&self) -> bool {
        let token = self.access_token.read().await;
        if token.is_none() {
            return false;
        }
        let expiration = self.token_expiration.read().await;
        expiration.ge(&SystemTime::now()
            .checked_add(Duration::from_secs(30))
            .unwrap_or(SystemTime::now()))
    }

    #[instrument(skip(self), level = "debug")]
    pub(super) async fn ensure_valid_token(&self) -> Result<(), BlizzardAPIClientError> {
        if self.is_access_token_valid().await {
            debug!("Access token is still valid, no refresh needed");
            return Ok(());
        }

        debug!("Access token is invalid or expired, attempting refresh");
        let mut refresh_guard = self.refresh_in_progress.lock().await;

        if let Some(refresh_receiver) = refresh_guard.take() {
            debug!("Token refresh already in progress, waiting for completion");
            drop(refresh_guard);
            refresh_receiver.await.map_err(|_| {
                error!("Token refresh was cancelled");
                BlizzardAPIClientError::AccessTokenFetchError(
                    "Token refresh was cancelled".to_string(),
                )
            })?
        } else {
            debug!("Initiating new token refresh");
            let (tx, rx) = tokio::sync::oneshot::channel();
            *refresh_guard = Some(rx);
            drop(refresh_guard);

            match self.get_new_access_token().await {
                Ok(_) => {
                    debug!("Token refresh completed successfully");
                    let _ = tx.send(Ok(()));
                    Ok(())
                }
                Err(e) => {
                    error!("Token refresh failed: {:?}", e);
                    let _ = tx.send(Err(e.clone()));
                    Err(e)
                }
            }
        }
    }

    fn get_token_url(&self) -> Url {
        let token_url = match self.region {
            Region::US | Region::EU | Region::KR | Region::TW => {
                "https://oauth.battle.net/token".to_string()
            }
            Region::CN => "https://oauth.battlenet.com.cn/token".to_string(),
        };

        Url::parse(&token_url).expect("Invalid token URL")
    }
}
