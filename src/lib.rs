//! Typed clients for Blizzard APIs.
//!
//! ```no_run
//! # #[cfg(feature = "wow-retail")]
//! # mod retail {
//! use ironforge::{BlizzardAPIClient, Region};
//!
//! async fn example(id: &str, secret: &str) -> ironforge::Result<()> {
//!     let client = BlizzardAPIClient::builder()
//!         .client_id(id).client_secret(secret).region(Region::US).build()?;
//!     let realm = client.world_of_warcraft().realms().get("area-52").await?;
//!     println!("{}", realm.name);
//!     Ok(())
//! }
//! # }
//! ```
//!
//! # WoW editions
//!
//! - `wow-retail` (default) provides retail resources and `SearchQuery`.
//! - `wow-classic` provides Classic progression and Era connected realms and auctions.
//! - `wow-forever` provides experimental ruleset and auction resources.
//! - `wow` enables all three. Disable default features to omit retail.
//!
//! All views on a [BlizzardAPIClient] share its token cache, connection pool
//! and rate limiter. Use [ApiResponse] for metadata on Blizzard links. See
//! [Error::http] for status and retry delays.
//!
//! # Migration between releases
//!
//! See the [migration guide](https://github.com/Nullpoint-Inc/ironforge/blob/main/MIGRATION.md).

pub mod api_client;
pub mod types;

pub mod client;
pub mod error;
pub mod locale;
pub mod namespace;
pub mod region;
#[cfg(feature = "wow-retail")]
pub mod world_of_warcraft;
#[cfg(feature = "wow-classic")]
pub mod world_of_warcraft_classic;
#[cfg(feature = "wow-classic")]
pub use world_of_warcraft_classic::{ClassicVersion, WorldOfWarcraftClassicClient};
#[cfg(feature = "wow-forever")]
pub mod world_of_warcraft_forever;
#[cfg(feature = "wow-forever")]
pub use world_of_warcraft_forever::WorldOfWarcraftForeverClient;
#[cfg(feature = "wow-common")]
pub mod wow_common;
pub use namespace::Namespace;

pub use client::{
    ApiResponse, BlizzardAPIClient, BlizzardAPIClientBuilder, ConditionalResponse,
    PendingAuthorization, RateLimiter, RetryPolicy, UserToken, Validators,
};
pub use error::{BlizzardAPIClientError as Error, Endpoint, HttpError, TransportError};
pub use locale::Locale;
pub use region::Region;
#[cfg(feature = "wow-retail")]
pub use world_of_warcraft::{SearchPaginator, SearchQuery, WorldOfWarcraftClient};

/// The result returned by Ironforge endpoints.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(feature = "wow-retail")]
#[cfg(doctest)]
#[doc = include_str!("../MIGRATION.md")]
struct MigrationExamples;

#[cfg(test)]
extern crate self as ironforge;
#[cfg(test)]
#[cfg(feature = "wow-retail")]
#[path = "../tests/field_audit/mod.rs"]
mod field_audit;
