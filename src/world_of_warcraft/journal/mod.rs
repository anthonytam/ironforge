pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{WorldOfWarcraftClient, types::common::SearchResponse, journal::types::*};

resource!(JournalApi, journal, {
    encounter(journal_encounter_id: u32) -> JournalEncounterResponse => get_journal_encounter;
    encounter_index() -> JournalEncounterIndexResponse => get_journal_encounter_index;
    encounter_search(options: &JournalEncounterSearchParameters) -> SearchResponse<JournalEncounterSearchResponseItem> => journal_encounter_search;
    expansion(journal_expansion_id: u32) -> JournalExpansionResponse => get_journal_expansion;
    expansion_index() -> JournalExpansionIndexResponse => get_journal_expansion_index;
    instance(journal_instance_id: u32) -> JournalInstanceResponse => get_journal_instance;
    instance_index() -> JournalInstanceIndexResponse => get_journal_instance_index;
    instance_media(journal_instance_id: u32) -> JournalInstanceMediaResponse => get_journal_instance_media;
});

impl WorldOfWarcraftClient {
    pub async fn get_journal_encounter(
        &self,
        journal_encounter_id: u32,
    ) -> Result<JournalEncounterResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/journal-encounter/{journal_encounter_id}"),
                "static",
            )
            .await
    }

    pub async fn get_journal_encounter_index(
        &self,
    ) -> Result<JournalEncounterIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/journal-encounter/index".to_string(), "static")
            .await
    }

    pub async fn journal_encounter_search(
        &self,
        options: &JournalEncounterSearchParameters,
    ) -> Result<SearchResponse<JournalEncounterSearchResponseItem>, BlizzardAPIClientError> {
        let mut query = super::SearchQuery::new();
        if let Some(page) = options._page {
            query = query.page(page);
        }
        if let Some(order) = &options.orderby {
            query = query.order_by(order);
        }
        if let Some(value) = &options.instance_name {
            let locale = options.locale.as_deref().unwrap_or("en_US");
            query = query.field(format!("instance.name.{locale}"), value);
        }
        self.search("journal-encounter", "static", &query).await
    }

    pub async fn get_journal_expansion(
        &self,
        journal_expansion_id: u32,
    ) -> Result<JournalExpansionResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/journal-expansion/{journal_expansion_id}"),
                "static",
            )
            .await
    }

    pub async fn get_journal_expansion_index(
        &self,
    ) -> Result<JournalExpansionIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/journal-expansion/index".to_string(), "static")
            .await
    }

    pub async fn get_journal_instance(
        &self,
        journal_instance_id: u32,
    ) -> Result<JournalInstanceResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/journal-instance/{journal_instance_id}"),
                "static",
            )
            .await
    }

    pub async fn get_journal_instance_index(
        &self,
    ) -> Result<JournalInstanceIndexResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize("/data/wow/journal-instance/index".to_string(), "static")
            .await
    }

    pub async fn get_journal_instance_media(
        &self,
        journal_instance_id: u32,
    ) -> Result<JournalInstanceMediaResponse, BlizzardAPIClientError> {
        self.client
            .request_and_deserialize(
                format!("/data/wow/media/journal-instance/{journal_instance_id}"),
                "static",
            )
            .await
    }
}
