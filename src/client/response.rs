//! Typed JSON responses for callers that need HTTP metadata.
use super::{BlizzardAPIClient, BlizzardAPIClientError};
use crate::world_of_warcraft::types::common::Href;
use serde::de::DeserializeOwned;

/// A successful JSON response with the HTTP status and original headers.
/// Resource methods return the decoded data directly.
#[derive(Debug)]
pub struct ApiResponse<T> {
    pub data: T,
    pub status: u16,
    headers: reqwest::header::HeaderMap,
}

impl<T> ApiResponse<T> {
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
    let data = response.json().await.map_err(|err| {
        BlizzardAPIClientError::DeserializationError(format!("Failed to decode JSON: {err}"))
    })?;
    Ok(ApiResponse {
        data,
        status,
        headers,
    })
}

impl BlizzardAPIClient {
    /// Follow a link on the configured API origin and retain its status and headers.
    ///
    /// ```no_run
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
    /// ```
    pub async fn get_href_with_metadata<T: DeserializeOwned>(
        &self,
        href: Href,
    ) -> crate::Result<ApiResponse<T>> {
        decode(self.send_href(href).await?).await
    }
}
