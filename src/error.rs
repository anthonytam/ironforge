use thiserror::Error;
#[derive(Error, Debug, Clone)]
pub enum BlizzardAPIClientError {
    #[error("Configuration error: {0}")]
    ConfigurationError(String),
    #[error("Client initialization failed: {0}")]
    ClientInitializationError(String),

    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    #[error("Access token fetch failed: {0}")]
    AccessTokenFetchError(String),
    #[error("Access token deserialization failed: {0}")]
    AccessTokenDeserializationError(String),
    #[error("Access token expired or invalid: {0}")]
    AccessTokenExpiredError(String),
    #[error("HTTP request failed: {status} - {message}")]
    HttpRequestError {
        status: u16,
        message: String,
        endpoint: String,
    },

    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Request timeout: {0}")]
    RequestTimeoutError(String),
    #[error("Rate limited: {0}")]
    RateLimitError(String),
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
    EndpointNotFoundError(String),
    #[error("API service unavailable: {0}")]
    ServiceUnavailableError(String),
    #[error("API internal error: {0}")]
    ApiInternalError(String),
    #[error("Unexpected error: {0}")]
    UnexpectedError(String),
}

impl BlizzardAPIClientError {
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
            BlizzardAPIClientError::HttpRequestError {
                status,
                message,
                endpoint,
            } => format!("HTTP {status} error for {endpoint}: {message}"),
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
