use std::{fmt, sync::Arc, time::Duration};
use thiserror::Error;

/// Origin of a failed request. Paths omit the host, query and fragment.
/// They can contain player names, so Debug and Display omit them too.
#[derive(Clone, PartialEq, Eq)]
pub enum Endpoint {
    OAuth,
    Api(String),
    Link(String),
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OAuth => "OAuth",
            Self::Api(_) => "API",
            Self::Link(_) => "API link",
        })
    }
}

impl fmt::Debug for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Details of the final non-successful response, after any configured retries.
#[derive(Clone, Debug, Error)]
#[error("{endpoint} returned HTTP {status}")]
pub struct HttpError {
    pub status: u16,
    pub endpoint: Endpoint,
    /// Delay requested by the server, independent of the client's backoff cap.
    pub retry_after: Option<Duration>,
}

/// A transport failure. The source is retained without its request URL.
#[derive(Clone, Error)]
#[error("{endpoint} request failed")]
pub struct TransportError {
    pub endpoint: Endpoint,
    #[source]
    source: Arc<dyn std::error::Error + Send + Sync>,
}

impl fmt::Debug for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TransportError")
            .field("endpoint", &self.endpoint)
            .finish_non_exhaustive()
    }
}

/// Failures returned by Ironforge. Use [Self::http] for HTTP metadata and
/// [Self::user_message] for a short description.
#[derive(Error, Debug, Clone)]
pub enum BlizzardAPIClientError {
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    #[error("Client initialization failed: {0}")]
    ClientInitializationError(String),

    #[error("Authentication failed: {0}")]
    AuthenticationError(HttpError),

    #[error("Access token fetch failed: {0}")]
    AccessTokenFetchError(String),
    #[error("Access token deserialization failed: {0}")]
    AccessTokenDeserializationError(String),
    #[error("Access token expired or invalid: {0}")]
    AccessTokenExpiredError(String),
    #[error("{0}")]
    HttpRequestError(HttpError),

    #[error("Network error: {0}")]
    NetworkError(#[source] TransportError),
    #[error("Request timeout: {0}")]
    RequestTimeoutError(#[source] TransportError),
    #[error("Rate limited: {0}")]
    RateLimitError(HttpError),
    #[error("Response deserialization failed: {0}")]
    DeserializationError(String),
    #[error("Missing required header: {0}")]
    MissingHeaderError(String),
    #[error("Invalid response format: {0}")]
    InvalidResponseError(String),
    #[error("Date parsing failed: {0}")]
    DateParsingError(String),
    #[error("Timezone conversion failed: {0}")]
    TimezoneError(String),
    #[error("API endpoint not found: {0}")]
    EndpointNotFoundError(HttpError),
    #[error("API service unavailable: {0}")]
    ServiceUnavailableError(HttpError),
    #[error("API internal error: {0}")]
    ApiInternalError(HttpError),
    #[error("Unexpected error: {0}")]
    UnexpectedError(String),
}

impl BlizzardAPIClientError {
    pub(crate) fn transport(endpoint: Endpoint, err: reqwest::Error) -> Self {
        let timeout = err.is_timeout();
        let details = TransportError {
            endpoint,
            source: Arc::new(err.without_url()),
        };
        if timeout {
            Self::RequestTimeoutError(details)
        } else {
            Self::NetworkError(details)
        }
    }

    /// Inspect HTTP failures without matching every status-specific variant.
    pub fn http(&self) -> Option<&HttpError> {
        match self {
            Self::HttpRequestError(e)
            | Self::AuthenticationError(e)
            | Self::RateLimitError(e)
            | Self::EndpointNotFoundError(e)
            | Self::ServiceUnavailableError(e)
            | Self::ApiInternalError(e) => Some(e),
            _ => None,
        }
    }

    /// Whether this error category can be transient. This does not enable
    /// retries or imply that the current request has any retry budget left.
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            BlizzardAPIClientError::NetworkError(_)
                | BlizzardAPIClientError::RequestTimeoutError(_)
                | BlizzardAPIClientError::RateLimitError(_)
                | BlizzardAPIClientError::ServiceUnavailableError(_)
                | BlizzardAPIClientError::ApiInternalError(_)
        )
    }

    /// Describe a failure without including server response bodies.
    pub fn user_message(&self) -> String {
        match self {
            BlizzardAPIClientError::ConfigurationError(msg) => {
                format!("Configuration issue: {msg}")
            }
            BlizzardAPIClientError::AuthenticationError(msg) => {
                format!("Authentication failed: {msg}")
            }
            BlizzardAPIClientError::AccessTokenExpiredError(_) => {
                "Access token has expired. Please check your credentials.".to_string()
            }
            BlizzardAPIClientError::HttpRequestError(details) => details.to_string(),
            BlizzardAPIClientError::NetworkError(msg) => {
                format!("Network connection issue: {msg}")
            }
            BlizzardAPIClientError::RequestTimeoutError(_) => {
                "Request timed out. Please try again.".to_string()
            }
            BlizzardAPIClientError::RateLimitError(_) => {
                "Rate limit exceeded. Please wait before making more requests.".to_string()
            }
            BlizzardAPIClientError::DeserializationError(msg) => {
                format!("Failed to parse API response: {msg}")
            }
            BlizzardAPIClientError::EndpointNotFoundError(endpoint) => {
                format!("API endpoint not found: {endpoint}")
            }
            BlizzardAPIClientError::ServiceUnavailableError(_) => {
                "Blizzard API service is temporarily unavailable.".to_string()
            }
            BlizzardAPIClientError::ApiInternalError(_) => {
                "Blizzard API encountered an internal error.".to_string()
            }
            _ => format!("An unexpected error occurred: {self}"),
        }
    }
}
