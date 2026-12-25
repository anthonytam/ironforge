use super::{BlizzardAPIClient, BlizzardAPIClientError, Region, Validators};
use crate::error::{Endpoint, HttpError};
use crate::types::Href;
use reqwest::Response;
#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
use serde::Deserialize;
use tracing::{debug, warn};
use url::Url;
#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
pub(crate) trait ApiRequestHelper {
    async fn request_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
    ) -> Result<T, BlizzardAPIClientError>;

    #[cfg(feature = "wow-retail")]
    async fn request_href_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        href: Href,
    ) -> Result<T, BlizzardAPIClientError>;
}

#[cfg(any(
    feature = "wow-retail",
    feature = "wow-classic",
    feature = "wow-forever"
))]
impl ApiRequestHelper for BlizzardAPIClient {
    #[tracing::instrument(skip_all)]
    async fn request_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
    ) -> Result<T, BlizzardAPIClientError> {
        decode_json(self.send_with_query(api_path, namespace, &[]).await?).await
    }

    #[tracing::instrument(skip_all)]
    #[cfg(feature = "wow-retail")]
    async fn request_href_and_deserialize<T: for<'de> Deserialize<'de>>(
        &self,
        href: Href,
    ) -> Result<T, BlizzardAPIClientError> {
        decode_json(self.send_href(href).await?).await
    }
}

// JSON errors can include input values. Keep server-controlled text out of diagnostics.
pub(crate) async fn decode_json<T: serde::de::DeserializeOwned>(
    response: Response,
) -> crate::Result<T> {
    #[cfg(test)]
    #[cfg(feature = "wow-retail")]
    if let Some(audit) = crate::field_audit::current() {
        return audit.decode(response).await;
    }
    response
        .json()
        .await
        .map_err(|_| BlizzardAPIClientError::DeserializationError("Invalid API response".into()))
}

// Avoid logging request URLs, headers, transport errors or response bodies.
pub(super) fn checked(
    result: reqwest::Result<Response>,
    endpoint: Endpoint,
) -> crate::Result<Response> {
    use BlizzardAPIClientError::*;
    let response =
        result.map_err(|err| BlizzardAPIClientError::transport(endpoint.clone(), err))?;
    let status = response.status();
    debug!(%endpoint, status=status.as_u16(), "Received response");
    if status.is_success() {
        return Ok(response);
    }
    let status = status.as_u16();
    warn!(%endpoint, status, "Request failed");
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(super::retry::parse_retry_after);
    let details = HttpError {
        status,
        endpoint,
        retry_after,
    };
    Err(match status {
        401 | 403 => AuthenticationError(details),
        404 => EndpointNotFoundError(details),
        429 => RateLimitError(details),
        503 => ServiceUnavailableError(details),
        500..=599 => ApiInternalError(details),
        _ => HttpRequestError(details),
    })
}

impl BlizzardAPIClient {
    #[cfg(any(
        feature = "wow-retail",
        feature = "wow-classic",
        feature = "wow-forever"
    ))]
    pub(crate) async fn send_with_query(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
        query: &[(String, String)],
    ) -> Result<Response, BlizzardAPIClientError> {
        self.send_authenticated(api_path, namespace, query, None, &Validators::default())
            .await
    }

    #[cfg(feature = "wow-retail")]
    pub(crate) async fn account_request<T: serde::de::DeserializeOwned>(
        &self,
        path: String,
        token: &super::UserToken,
    ) -> crate::Result<T> {
        decode_json(
            self.send_authenticated(
                path,
                crate::Namespace::Profile,
                &[],
                Some(token),
                &Validators::default(),
            )
            .await?,
        )
        .await
    }

    #[cfg(any(
        feature = "wow-retail",
        feature = "wow-classic",
        feature = "wow-forever"
    ))]
    pub(super) async fn send_authenticated(
        &self,
        api_path: String,
        namespace: impl AsRef<str>,
        query: &[(String, String)],
        user: Option<&super::UserToken>,
        validators: &Validators,
    ) -> crate::Result<Response> {
        let mut url = self.get_api_url();
        url.set_path(&api_path);
        url.query_pairs_mut()
            .extend_pairs(query)
            .append_pair("locale", &self.locale.to_string());
        let endpoint = Endpoint::Api(url.path().to_owned());
        let request = self.reqwest_client.get(url).header(
            "Battlenet-Namespace",
            crate::namespace::qualify(namespace.as_ref(), self.region),
        );
        self.send_validated_get(request, endpoint, user, validators)
            .await
    }

    pub(crate) async fn send_href(&self, href: Href) -> Result<Response, BlizzardAPIClientError> {
        self.send_href_with_validators(href, &Validators::default())
            .await
    }

    pub(super) async fn send_href_with_validators(
        &self,
        href: Href,
        validators: &Validators,
    ) -> crate::Result<Response> {
        let url = self.validated_href(&href)?;
        let endpoint = Endpoint::Link(url.path().to_owned());
        self.send_validated_get(self.reqwest_client.get(url), endpoint, None, validators)
            .await
    }

    async fn send_validated_get(
        &self,
        request: reqwest::RequestBuilder,
        endpoint: Endpoint,
        user: Option<&super::UserToken>,
        validators: &Validators,
    ) -> crate::Result<Response> {
        let request = validators.apply(request)?;
        let result = self.send_attempts(request, user).await?;
        // Only an actual conditional GET can succeed without a response body.
        match result {
            Ok(response)
                if !validators.is_empty()
                    && response.status() == reqwest::StatusCode::NOT_MODIFIED =>
            {
                Ok(response)
            }
            other => checked(other, endpoint),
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
