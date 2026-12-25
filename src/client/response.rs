//! Typed JSON responses for callers that need HTTP metadata.
use super::BlizzardAPIClient;
use crate::types::Href;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::time::SystemTime;

/// Cache validators from one resource. Store these only after successfully
/// processing its data. Keep different URLs, regions, locales and editions separate.
/// Empty validators request the initial snapshot without conditions.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Validators {
    /// Original Last-Modified HTTP date.
    pub last_modified: Option<String>,
    /// A single quoted entity tag, including its optional weak prefix.
    pub etag: Option<String>,
}

fn valid_tag(tag: &str) -> bool {
    let tag = tag.strip_prefix("W/").unwrap_or(tag);
    tag.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .is_some_and(|s| s.bytes().all(|b| b == b'!' || (b'#'..=b'~').contains(&b)))
}

impl Validators {
    /// True if the next poll will be unconditional.
    pub fn is_empty(&self) -> bool {
        self.last_modified.is_none() && self.etag.is_none()
    }

    pub(super) fn apply(
        &self,
        mut request: reqwest::RequestBuilder,
    ) -> crate::Result<reqwest::RequestBuilder> {
        use reqwest::header::{IF_MODIFIED_SINCE, IF_NONE_MATCH};
        if let Some(date) = &self.last_modified {
            if httpdate::parse_http_date(date).is_err() {
                return Err(crate::Error::ConfigurationError(
                    "Invalid Last-Modified validator".into(),
                ));
            }
            request = request.header(IF_MODIFIED_SINCE, date);
        }
        if let Some(tag) = &self.etag {
            if !valid_tag(tag) {
                return Err(crate::Error::ConfigurationError(
                    "Invalid ETag validator".into(),
                ));
            }
            request = request.header(IF_NONE_MATCH, tag);
        }
        Ok(request)
    }
}

/// Outcome of a conditional GET. A 304 has no JSON body.
#[derive(Debug)]
pub enum ConditionalResponse<T> {
    /// A fresh snapshot, including the initial unconditional response.
    Modified(ApiResponse<T>),
    /// Keep the previous snapshot and validators.
    NotModified,
}

/// A successful JSON response with the HTTP status and original headers.
/// Resource methods return the decoded data directly.
pub struct ApiResponse<T> {
    pub data: T,
    pub status: u16,
    headers: reqwest::header::HeaderMap,
}

impl<T> std::fmt::Debug for ApiResponse<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApiResponse")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

impl<T> ApiResponse<T> {
    /// Parse the Last-Modified HTTP date, if present and valid.
    pub fn last_modified(&self) -> Option<SystemTime> {
        httpdate::parse_http_date(self.header("last-modified")?).ok()
    }

    /// Return the original entity tag, including quotes and any weak prefix.
    pub fn etag(&self) -> Option<&str> {
        self.header("etag").filter(|tag| valid_tag(tag))
    }

    /// Copy usable validators for the next request to this resource.
    pub fn validators(&self) -> Validators {
        Validators {
            last_modified: self
                .header("last-modified")
                .filter(|date| httpdate::parse_http_date(date).is_ok())
                .map(str::to_owned),
            etag: self.etag().map(str::to_owned),
        }
    }

    /// Look up the first value by case-insensitive name. Missing headers and
    /// values that cannot be represented as visible ASCII return `None`.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name)?.to_str().ok()
    }
}

async fn decode<T: DeserializeOwned>(
    mut response: reqwest::Response,
) -> crate::Result<ApiResponse<T>> {
    let status = response.status().as_u16();
    let headers = std::mem::take(response.headers_mut());
    let data = super::request::decode_json(response).await?;
    Ok(ApiResponse {
        data,
        status,
        headers,
    })
}

async fn conditional<T: DeserializeOwned>(
    response: reqwest::Response,
) -> crate::Result<ConditionalResponse<T>> {
    if response.status() == reqwest::StatusCode::NOT_MODIFIED {
        return Ok(ConditionalResponse::NotModified);
    }
    decode(response).await.map(ConditionalResponse::Modified)
}

impl BlizzardAPIClient {
    /// Poll a link on the configured API origin with previously saved validators.
    /// Start with [Validators::default] and reuse [ApiResponse::validators] on success.
    pub async fn get_href_if_modified<T: DeserializeOwned>(
        &self,
        href: Href,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<T>> {
        conditional(self.send_href_with_validators(href, validators).await?).await
    }

    /// Follow a link on the configured API origin and retain its status and headers.
    ///
    /// ```no_run
    /// # #[cfg(feature = "wow-retail")]
    /// # mod retail {
    /// use ironforge::{WorldOfWarcraftClient, world_of_warcraft::connected_realm::types::ConnectedRealm};
    ///
    /// async fn example(wow: &WorldOfWarcraftClient) -> ironforge::Result<()> {
    ///     let index = wow.connected_realms().index().await?;
    ///     for href in index.connected_realms {
    ///         let response = wow.client.get_href_with_metadata::<ConnectedRealm>(href).await?;
    ///         println!("Realm {} updated {:?}", response.data.id, response.header("Last-Modified"));
    ///     }
    ///     Ok(())
    /// }
    /// # }
    /// ```
    pub async fn get_href_with_metadata<T: DeserializeOwned>(
        &self,
        href: Href,
    ) -> crate::Result<ApiResponse<T>> {
        decode(self.send_href(href).await?).await
    }
}

#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
impl BlizzardAPIClient {
    pub(crate) async fn api_with_metadata<T: DeserializeOwned>(
        &self,
        path: String,
        namespace: impl AsRef<str>,
    ) -> crate::Result<ApiResponse<T>> {
        decode(self.send_with_query(path, namespace, &[]).await?).await
    }

    pub(crate) async fn api_if_modified<T: DeserializeOwned>(
        &self,
        path: String,
        namespace: impl AsRef<str>,
        validators: &Validators,
    ) -> crate::Result<ConditionalResponse<T>> {
        conditional(
            self.send_authenticated(path, namespace, &[], None, validators)
                .await?,
        )
        .await
    }
}
