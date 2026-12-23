//! Typed clients for Blizzard APIs.
//!
//! ```no_run
//! use ironforge::{BlizzardAPIClient, Region};
//!
//! async fn example(id: &str, secret: &str) -> ironforge::Result<()> {
//!     let client = BlizzardAPIClient::builder()
//!         .client_id(id).client_secret(secret).region(Region::US).build()?;
//!     let realm = client.world_of_warcraft().realms().get("area-52").await?;
//!     println!("{}", realm.name);
//!     Ok(())
//! }
//! ```
pub mod api_client;
pub mod types;

pub mod client;
pub mod error;
pub mod locale;
pub mod namespace;
pub mod region;
pub mod world_of_warcraft;
pub use namespace::Namespace;

pub use client::{
    ApiResponse, BlizzardAPIClient, BlizzardAPIClientBuilder, RateLimiter, RetryPolicy,
};
pub use error::{BlizzardAPIClientError as Error, Endpoint, HttpError, TransportError};
pub use locale::Locale;
pub use region::Region;
pub use world_of_warcraft::{SearchQuery, WorldOfWarcraftClient};

/// The result returned by Ironforge endpoints.
pub type Result<T> = std::result::Result<T, Error>;
