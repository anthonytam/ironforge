//! Metadata from a successful GET and validators for later polls.
use super::{BlizzardAPIClient, BlizzardAPIClientError as Error};
use reqwest::{
    Response, StatusCode,
    header::{ETAG, HeaderMap, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED},
};
use serde::de::DeserializeOwned;
use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub struct ApiResponse<T> {
    pub data: T,
    pub last_modified: Option<OffsetDateTime>,
    pub etag: Option<String>,
}

#[derive(Debug, Clone)]
pub enum ConditionalResponse<T> {
    Modified(ApiResponse<T>),
    NotModified,
}

/// Pass the previous response's validators for the same URL, namespace and locale.
/// Empty validators perform an unconditional fetch.
#[derive(Default, Debug, Clone)]
pub struct Validators {
    pub last_modified: Option<OffsetDateTime>,
    pub etag: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn validators(&self) -> Validators {
        Validators {
            last_modified: self.last_modified,
            etag: self.etag.clone(),
        }
    }
}

impl From<OffsetDateTime> for Validators {
    fn from(value: OffsetDateTime) -> Self {
        Self {
            last_modified: Some(value),
            etag: None,
        }
    }
}

impl Validators {
    fn headers(self) -> Result<HeaderMap, Error> {
        let mut headers = HeaderMap::new();
        if let Some(tag) = self.etag {
            headers.insert(
                IF_NONE_MATCH,
                tag.parse()
                    .map_err(|_| Error::ConfigurationError("Invalid ETag".into()))?,
            );
        }
        if let Some(date) = self.last_modified {
            if !(0..253402300800).contains(&date.unix_timestamp()) {
                return Err(Error::ConfigurationError("Invalid HTTP date".into()));
            }
            let value = httpdate::fmt_http_date(date.into());
            headers.insert(IF_MODIFIED_SINCE, value.parse().expect("valid HTTP date"));
        }
        Ok(headers)
    }
}

async fn decode<T: DeserializeOwned>(response: Response) -> Result<ConditionalResponse<T>, Error> {
    if response.status() == StatusCode::NOT_MODIFIED {
        return Ok(ConditionalResponse::NotModified);
    }
    let headers = response.headers();
    let last_modified = headers
        .get(LAST_MODIFIED)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| httpdate::parse_http_date(v).ok())
        .map(OffsetDateTime::from);
    let etag = headers
        .get(ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let data = response
        .json()
        .await
        .map_err(|e| Error::DeserializationError(e.to_string()))?;
    Ok(ConditionalResponse::Modified(ApiResponse {
        data,
        last_modified,
        etag,
    }))
}

impl BlizzardAPIClient {
    /// Get data and validators in a single request.
    pub async fn get_with_metadata<T: DeserializeOwned>(
        &self,
        path: &str,
        namespace: impl AsRef<str>,
    ) -> Result<ApiResponse<T>, Error> {
        match self
            .get_if_modified(path, namespace, Validators::default())
            .await?
        {
            ConditionalResponse::Modified(response) => Ok(response),
            ConditionalResponse::NotModified => Err(Error::InvalidResponseError(
                "Unexpected 304 without validators".into(),
            )),
        }
    }

    /// A 304 is returned without attempting to deserialize a body.
    pub async fn get_if_modified<T: DeserializeOwned>(
        &self,
        path: &str,
        namespace: impl AsRef<str>,
        validators: impl Into<Validators>,
    ) -> Result<ConditionalResponse<T>, Error> {
        let response = self
            .send_endpoint(path, namespace.as_ref(), &[], validators.into().headers()?)
            .await?;
        decode(response).await
    }
}
