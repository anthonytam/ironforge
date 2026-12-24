//! Public character housing.
pub mod types;

use super::WorldOfWarcraftClient;
use crate::{Namespace, api_client::ApiRequestHelper};
use types::CharacterHouseResponse;

resource!(CharacterHouseApi, character_houses);

impl CharacterHouseApi<'_> {
    /// Request a numbered house, for example `1` for `house-1`.
    /// A missing house propagates the API's not-found error.
    pub async fn summary(
        &self,
        realm_slug: &str,
        character_name: &str,
        house_number: u32,
    ) -> crate::Result<CharacterHouseResponse> {
        self.wow.client.request_and_deserialize(
            format!("/profile/wow/character/{realm_slug}/{character_name}/house/house-{house_number}"),
            Namespace::Profile,
        ).await
    }
}
