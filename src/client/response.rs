use super::BlizzardAPIClientError as Error;
use reqwest::Response;
use serde::de::DeserializeOwned;

/// Track field paths only on failures so successful large snapshots retain
/// serde_json's fast path. Never include the entire response in an error.
pub(crate) async fn decode_data<T: DeserializeOwned>(
    response: Response,
    context: &str,
) -> Result<T, Error> {
    let bytes = response.bytes().await.map_err(|err| {
        if err.is_timeout() {
            Error::RequestTimeoutError(format!("Reading {context}"))
        } else {
            Error::NetworkError(format!("Reading {context}: {err}"))
        }
    })?;
    serde_json::from_slice(&bytes).map_err(|original| {
        let mut deserializer = serde_json::Deserializer::from_slice(&bytes);
        let details = match serde_path_to_error::deserialize::<_, T>(&mut deserializer) {
            Err(err) => format!("{}: {}", err.path(), err.inner()),
            Ok(_) => original.to_string(),
        };
        Error::DeserializationError(format!("{context}: {details}"))
    })
}
