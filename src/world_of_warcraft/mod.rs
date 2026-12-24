//! Retail World of Warcraft resources.
//!
//! Start with [BlizzardAPIClient::world_of_warcraft]. Resource views borrow
//! the client, so repeated calls share connections and rate limits.
//! Realm methods take a slug such as `area-52`. Connected realm resources
//! use numeric IDs shared by one or more realms.
//!
//! Public profiles use application credentials. Private account endpoints
//! require [WorldOfWarcraftClient::account] with a [crate::UserToken].
//! Use [SearchQuery] for custom filters and [SearchPaginator] to request
//! one page at a time.

use crate::api_client::{ApiRequestHelper, BlizzardAPIClient, BlizzardAPIClientError};
use serde::Deserialize;
use time::{OffsetDateTime, format_description::well_known::Rfc2822};
use tracing::{info, instrument};
use types::common::Href;

// Accessors borrow the authenticated client. Endpoint implementations live
// directly on the resource structs and need no entry in a forwarding table.
macro_rules! resource {
    ($name:ident, $accessor:ident) => {
        #[doc = concat!("Borrowed access to the `", stringify!($accessor), "` endpoints.")]
        #[derive(Clone, Copy)]
        pub struct $name<'a> {
            wow: &'a WorldOfWarcraftClient,
        }

        impl WorldOfWarcraftClient {
            #[doc = concat!("Borrow the `", stringify!($accessor), "` endpoints.")]
            pub fn $accessor(&self) -> $name<'_> {
                $name { wow: self }
            }
        }
    };
}

pub mod search;
pub mod types;
pub use search::{SearchPaginator, SearchQuery};

pub mod account;
pub mod achievements;
pub mod auction_house;
pub mod azerite_essence;
pub mod character_achievements;
pub mod character_appearance;
pub mod character_collections;
pub mod character_encounters;
pub mod character_equipment;
pub mod character_house;
pub mod character_hunter_pets;
pub mod character_media;
pub mod character_mythic_keystone_profile;
pub mod character_professions;
pub mod character_profile;
pub mod character_pvp;
pub mod character_quests;
pub mod character_reputations;
pub mod character_soulbinds;
pub mod character_specializations;
pub mod character_statistics;
pub mod character_titles;
pub mod connected_realm;
pub mod covenant;
pub mod creature;
pub mod guild;
pub mod guild_crest;
pub mod heirloom;
pub mod housing;
pub mod item;
pub mod item_appearance;
pub mod journal;
pub mod media_search;
pub mod modified_crafting;
pub mod mount;
pub mod mythic_keystone_affix;
pub mod mythic_keystone_dungeon;
pub mod mythic_keystone_leaderboard;
pub mod mythic_raid_leaderboard;
pub mod neighborhood;
pub mod pet;
pub mod playable_class;
pub mod playable_race;
pub mod playable_specialization;
pub mod power_type;
pub mod profession;
pub mod pvp_season;
pub mod pvp_tier;
pub mod quest;
pub mod realm;
pub mod region;
pub mod reputations;
pub mod spell;
pub mod talent;
pub mod tech_talent;
pub mod title;
pub mod toy;
pub mod wow_token;

/// Typed WoW resources sharing an authenticated [BlizzardAPIClient].
/// Obtain this view with [BlizzardAPIClient::world_of_warcraft].
/// Use [Self::account] with a user grant for private profiles.
#[derive(Clone)]
pub struct WorldOfWarcraftClient {
    /// Shared transport, application token cache and request budget.
    pub client: BlizzardAPIClient,
}

impl WorldOfWarcraftClient {
    /// Wrap an existing client without making a request.
    pub fn get(client: BlizzardAPIClient) -> WorldOfWarcraftClient {
        info!("Creating World of Warcraft client");
        WorldOfWarcraftClient { client }
    }

    /// Request a Blizzard link and parse the Last-Modified header.
    /// This sends a GET even when the resource has not changed.
    #[instrument(skip_all)]
    pub async fn get_last_update(
        &self,
        href: Href,
    ) -> Result<OffsetDateTime, BlizzardAPIClientError> {
        let response = self.client.send_href(href).await?;
        let value = response
            .headers()
            .get("Last-Modified")
            .ok_or_else(|| BlizzardAPIClientError::MissingHeaderError("Last-Modified".into()))?
            .to_str()
            .map_err(|_| {
                BlizzardAPIClientError::DeserializationError("Invalid Last-Modified header".into())
            })?;
        OffsetDateTime::parse(value, &Rfc2822).map_err(|_| {
            BlizzardAPIClientError::DateParsingError("Invalid Last-Modified date".into())
        })
    }

    /// Follow a link on the configured API origin and decode JSON as `T`.
    /// Use [BlizzardAPIClient::get_href_with_metadata] to inspect headers too.
    #[instrument(skip_all)]
    pub async fn get_href_data<T: for<'de> Deserialize<'de>>(
        &self,
        href: &Href,
    ) -> Result<T, BlizzardAPIClientError> {
        self.client.request_href_and_deserialize(href.clone()).await
    }
}
