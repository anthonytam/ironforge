//! Compatibility exports for the original client API.
#[cfg(feature = "wow-retail")]
pub(crate) use crate::client::ApiRequestHelper;
pub use crate::client::{BlizzardAPIClient, BlizzardAPIClientBuilder};
pub use crate::{error::BlizzardAPIClientError, locale::Locale, region::Region};
