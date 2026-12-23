use super::{BlizzardAPIClient, BlizzardAPIClientError, Region};
use crate::world_of_warcraft::types::common::Href;
use reqwest::Response;
use serde::Deserialize;
use tracing::{debug, error, info, instrument, warn};
use url::Url;
#[allow(async_fn_in_trait)]
pub trait ApiRequestHelper {
    async fn request_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
    ) -> Result<T, BlizzardAPIClientError>;

    async fn request_href_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        href: Href,
    ) -> Result<T, BlizzardAPIClientError>;
}

impl ApiRequestHelper for BlizzardAPIClient {
    #[instrument(skip(self, namespace), fields(endpoint = %api_path, namespace = %namespace.as_ref()), level = "info")]
    async fn request_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
    ) -> Result<T, BlizzardAPIClientError> {
        info!(
            "Requesting and deserializing data from endpoint: {}",
            api_path
        );

        let response = self
            .send_with_query(api_path.clone(), namespace, &[])
            .await?;

        debug!("Deserializing response from endpoint: {}", api_path);
        let result = response.json::<T>().await.map_err(|e| {
            BlizzardAPIClientError::DeserializationError(format!(
                "Failed to deserialize response from {api_path}: {e}"
            ))
        });

        match &result {
            Ok(_) => info!(
                "Successfully deserialized response from endpoint: {}",
                api_path
            ),
            Err(e) => error!(
                "Failed to deserialize response from endpoint {}: {:?}",
                api_path, e
            ),
        }

        result
    }

    #[instrument(skip(self), fields(href = %href.href), level = "info")]
    async fn request_href_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        href: Href,
    ) -> Result<T, BlizzardAPIClientError> {
        info!("Requesting and deserializing data from HREF: {}", href.href);

        let response = self.send_href(href.clone()).await?;

        debug!("Deserializing response from HREF: {}", href.href);
        let result = response.json::<T>().await.map_err(|e| {
            BlizzardAPIClientError::DeserializationError(format!(
                "Failed to deserialize response from href {}: {}",
                href.href, e
            ))
        });

        match &result {
            Ok(_) => info!(
                "Successfully deserialized response from HREF: {}",
                href.href
            ),
            Err(e) => error!(
                "Failed to deserialize response from HREF {}: {:?}",
                href.href, e
            ),
        }

        result
    }
}

impl BlizzardAPIClient {
    #[instrument(skip(self, namespace), fields(endpoint = %api_path, namespace = %namespace.as_ref()), level = "info")]
    #[deprecated(
        note = "Use a resource method or get_with_metadata() instead. This method will be removed in v1.0.0."
    )]
    pub async fn send_request(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
    ) -> Result<Response, BlizzardAPIClientError> {
        self.send_with_query(api_path, namespace, &[]).await
    }

    pub(crate) async fn send_with_query(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
        query: &[(String, String)],
    ) -> Result<Response, BlizzardAPIClientError> {
        info!("Sending API request to endpoint: {}", api_path);

        let mut api_url = self.get_api_url();
        api_url.set_path(&api_path);
        api_url.query_pairs_mut().extend_pairs(query);
        api_url
            .query_pairs_mut()
            .append_pair("locale", &self.locale.to_string());

        debug!("Making HTTP request to: {}", api_url);

        let request = self.reqwest_client.get(api_url.as_str()).header(
            "Battlenet-Namespace",
            crate::namespace::qualify(namespace.as_ref(), self.region),
        );
        let response = self.send_attempts(request).await?;

        match response {
            Ok(response) => {
                let status = response.status();
                debug!("Received response with status: {}", status);

                if !response.status().is_success() {
                    let status = response.status().as_u16();
                    let error_text = response
                        .text()
                        .await
                        .unwrap_or_else(|_| "Unknown error".to_string());

                    warn!("API request failed with status {}: {}", status, error_text);

                    return match status {
                        401 => Err(BlizzardAPIClientError::AuthenticationError(format!(
                            "Invalid or expired access token for endpoint {api_path}: {error_text}"
                        ))),
                        403 => Err(BlizzardAPIClientError::AuthenticationError(format!(
                            "Access forbidden for endpoint {api_path}: {error_text}"
                        ))),
                        404 => Err(BlizzardAPIClientError::EndpointNotFoundError(api_path)),
                        429 => Err(BlizzardAPIClientError::RateLimitError(format!(
                            "Rate limited for endpoint {api_path}: {error_text}"
                        ))),
                        503 => Err(BlizzardAPIClientError::ServiceUnavailableError(format!(
                            "Blizzard API service unavailable for endpoint {api_path}: {error_text}"
                        ))),
                        500..=599 => Err(BlizzardAPIClientError::ApiInternalError(format!(
                            "Blizzard API internal error for endpoint {api_path}: {error_text}"
                        ))),
                        _ => Err(BlizzardAPIClientError::HttpRequestError {
                            status,
                            message: error_text,
                            endpoint: api_path,
                        }),
                    };
                }

                info!("API request completed successfully with status: {}", status);
                Ok(response)
            }
            Err(e) => {
                if e.is_timeout() {
                    warn!("Request timeout for endpoint {}: {}", api_path, e);
                    Err(BlizzardAPIClientError::RequestTimeoutError(format!(
                        "Request timeout for endpoint {api_path}: {e}"
                    )))
                } else if e.is_connect() {
                    error!("Network error for endpoint {}: {}", api_path, e);
                    Err(BlizzardAPIClientError::NetworkError(format!(
                        "Network error for endpoint {api_path}: {e}"
                    )))
                } else {
                    error!("Request failed for endpoint {}: {}", api_path, e);
                    Err(BlizzardAPIClientError::NetworkError(format!(
                        "Request failed for endpoint {api_path}: {e}"
                    )))
                }
            }
        }
    }

    #[deprecated(
        note = "Use get_href_data() on the WoW client or get_href_with_metadata() instead. This method will be removed in v1.0.0."
    )]
    pub async fn send_request_to_href(
        &self,
        href: Href,
    ) -> Result<Response, BlizzardAPIClientError> {
        self.send_href(href).await
    }

    #[instrument(skip(self), fields(href = %href.href), level = "info")]
    pub(crate) async fn send_href(&self, href: Href) -> Result<Response, BlizzardAPIClientError> {
        let request_url = self.validated_href(&href)?;
        let request = self.reqwest_client.get(request_url.as_str());
        let response = self.send_attempts(request).await?;

        match response {
            Ok(response) => {
                let status = response.status();
                debug!("Received HREF response with status: {}", status);

                if !response.status().is_success() {
                    let status = response.status().as_u16();
                    let error_text = response
                        .text()
                        .await
                        .unwrap_or_else(|_| "Unknown error".to_string());

                    warn!("HREF request failed with status {}: {}", status, error_text);

                    return match status {
                        401 => Err(BlizzardAPIClientError::AuthenticationError(format!(
                            "Invalid or expired access token for href {}: {}",
                            href.href, error_text
                        ))),
                        403 => Err(BlizzardAPIClientError::AuthenticationError(format!(
                            "Access forbidden for href {}: {}",
                            href.href, error_text
                        ))),
                        404 => Err(BlizzardAPIClientError::EndpointNotFoundError(href.href)),
                        429 => Err(BlizzardAPIClientError::RateLimitError(format!(
                            "Rate limited for href {}: {}",
                            href.href, error_text
                        ))),
                        503 => Err(BlizzardAPIClientError::ServiceUnavailableError(format!(
                            "Blizzard API service unavailable for href {}: {}",
                            href.href, error_text
                        ))),
                        500..=599 => Err(BlizzardAPIClientError::ApiInternalError(format!(
                            "Blizzard API internal error for href {}: {}",
                            href.href, error_text
                        ))),
                        _ => Err(BlizzardAPIClientError::HttpRequestError {
                            status,
                            message: error_text,
                            endpoint: href.href,
                        }),
                    };
                }

                info!(
                    "HREF request completed successfully with status: {}",
                    status
                );
                Ok(response)
            }
            Err(e) => {
                if e.is_timeout() {
                    warn!("Request timeout for href {}: {}", href.href, e);
                    Err(BlizzardAPIClientError::RequestTimeoutError(format!(
                        "Request timeout for href {}: {}",
                        href.href, e
                    )))
                } else if e.is_connect() {
                    error!("Network error for href {}: {}", href.href, e);
                    Err(BlizzardAPIClientError::NetworkError(format!(
                        "Network error for href {}: {}",
                        href.href, e
                    )))
                } else {
                    error!("Request failed for href {}: {}", href.href, e);
                    Err(BlizzardAPIClientError::NetworkError(format!(
                        "Request failed for href {}: {}",
                        href.href, e
                    )))
                }
            }
        }
    }

    // Validate before spending quota, fetching credentials or sending a request.
    fn validated_href(&self, href: &Href) -> Result<Url, BlizzardAPIClientError> {
        let invalid = || {
            BlizzardAPIClientError::InvalidResponseError(
                "Expected a link to the configured Blizzard API origin".into(),
            )
        };
        let mut url = Url::parse(&href.href).map_err(|_| invalid())?;
        if url.origin() != self.get_api_url().origin()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
        {
            return Err(invalid());
        }
        if !url.query_pairs().any(|(key, _)| key == "locale") {
            url.query_pairs_mut()
                .append_pair("locale", &self.locale.to_string());
        }
        Ok(url)
    }

    fn get_api_url(&self) -> Url {
        #[cfg(test)]
        if let Some(origin) = &self.mock_origin {
            return origin.clone();
        }
        let base_url = match self.region {
            Region::US | Region::EU | Region::KR | Region::TW => {
                format!("https://{}.api.blizzard.com", self.region)
            }
            Region::CN => "https://gateway.battlenet.com.cn".to_string(),
        };

        Url::parse(&base_url).expect("Invalid API base URL")
    }
}
