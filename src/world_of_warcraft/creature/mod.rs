pub mod types;

use super::{
    WorldOfWarcraftClient,
    creature::types::{
        CreatureFamily, CreatureFamilyIndex, CreatureSearchParameters, CreatureSearchResponse,
        CreatureType, CreatureTypesIndex,
    },
};
use crate::{
    api_client::{ApiRequestHelper, BlizzardAPIClientError},
    world_of_warcraft::creature::types::{Creature, CreatureDisplayMedia, CreatureFamilyMedia},
};

resource!(CreatureApi, creatures);

impl<'a> CreatureApi<'a> {
    /// Fetch creature details by creature ID.
    pub async fn get(&self, id: u32) -> Result<Creature, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(format!("/data/wow/creature/{id}"), crate::Namespace::Static)
            .await
    }

    /// List the available creature families.
    pub async fn family_index(&self) -> Result<CreatureFamilyIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/creature-family/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch model assets by creature display ID. A creature may have several displays.
    pub async fn display_media(
        &self,
        id: u32,
    ) -> Result<CreatureDisplayMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/creature-display/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a creature family by family ID.
    pub async fn family(&self, id: u32) -> Result<CreatureFamily, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/creature-family/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch the icon for a creature family.
    pub async fn family_media(
        &self,
        id: u32,
    ) -> Result<CreatureFamilyMedia, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/creature-family/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List the available creature types.
    pub async fn type_index(&self) -> Result<CreatureTypesIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/creature-type/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a creature type by type ID.
    pub async fn creature_type(&self, id: u32) -> Result<CreatureType, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/creature-type/{id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Search creatures and return one page of localized matches.
    pub async fn search(
        &self,
        params: &CreatureSearchParameters,
    ) -> Result<CreatureSearchResponse, BlizzardAPIClientError> {
        self.search_with(&self.search_query(params)).await
    }

    /// Search creatures one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::creature::types::CreatureSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &CreatureSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.creatures().search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn search_pages(
        &self,
        params: &CreatureSearchParameters,
    ) -> crate::SearchPaginator<'a, types::CreatureSearchResponseItem> {
        Self::SEARCH.pages(self.wow, self.search_query(params))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<CreatureSearchResponse> {
        Self::SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::CreatureSearchResponseItem> {
        Self::SEARCH.pages(self.wow, query.clone())
    }

    const SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "creature",
        namespace: crate::Namespace::Static,
    };

    fn search_query(&self, params: &CreatureSearchParameters) -> crate::SearchQuery {
        super::SearchQuery::ordered(params._page, params.orderby.as_deref()).localized(
            "name",
            params.name.as_deref(),
            params.locale.as_deref(),
            self.wow.client.locale(),
        )
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(note = "Use creatures().get() instead. This method will be removed in v1.0.0.")]
    pub async fn get_creature(&self, id: u32) -> Result<Creature, BlizzardAPIClientError> {
        self.creatures().get(id).await
    }

    #[deprecated(
        note = "Use creatures().family_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_family_index(
        &self,
    ) -> Result<CreatureFamilyIndex, BlizzardAPIClientError> {
        self.creatures().family_index().await
    }

    #[deprecated(
        note = "Use creatures().display_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_display_media(
        &self,
        id: u32,
    ) -> Result<CreatureDisplayMedia, BlizzardAPIClientError> {
        self.creatures().display_media(id).await
    }

    #[deprecated(note = "Use creatures().family() instead. This method will be removed in v1.0.0.")]
    pub async fn get_creature_family(
        &self,
        id: u32,
    ) -> Result<CreatureFamily, BlizzardAPIClientError> {
        self.creatures().family(id).await
    }

    #[deprecated(
        note = "Use creatures().family_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_family_media(
        &self,
        id: u32,
    ) -> Result<CreatureFamilyMedia, BlizzardAPIClientError> {
        self.creatures().family_media(id).await
    }

    #[deprecated(
        note = "Use creatures().type_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_type_index(
        &self,
    ) -> Result<CreatureTypesIndex, BlizzardAPIClientError> {
        self.creatures().type_index().await
    }

    #[deprecated(
        note = "Use creatures().creature_type() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_creature_type(&self, id: u32) -> Result<CreatureType, BlizzardAPIClientError> {
        self.creatures().creature_type(id).await
    }

    #[deprecated(note = "Use creatures().search() instead. This method will be removed in v1.0.0.")]
    pub async fn search_creatures(
        &self,
        params: &CreatureSearchParameters,
    ) -> Result<CreatureSearchResponse, BlizzardAPIClientError> {
        self.creatures().search(params).await
    }
}
