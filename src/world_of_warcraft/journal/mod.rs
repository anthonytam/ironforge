pub mod types;

use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

use super::{WorldOfWarcraftClient, journal::types::*};

resource!(JournalApi, journal);

impl<'a> JournalApi<'a> {
    /// Read encounter mechanics, creatures and loot.
    pub async fn encounter(
        &self,
        journal_encounter_id: u32,
    ) -> Result<JournalEncounterResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/journal-encounter/{journal_encounter_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List encounters in the adventure journal.
    pub async fn encounter_index(
        &self,
    ) -> Result<JournalEncounterIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/journal-encounter/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Search encounters and return one page of localized matches.
    pub async fn encounter_search(
        &self,
        options: &JournalEncounterSearchParameters,
    ) -> Result<JournalEncounterSearchResponse, BlizzardAPIClientError> {
        self.encounter_search_with(&self.encounter_search_query(options))
            .await
    }

    /// Search journal encounters one page at a time, starting at the requested page.
    /// Only the client is borrowed. See [`SearchPaginator`](crate::SearchPaginator).
    ///
    /// ```no_run
    /// # use ironforge::world_of_warcraft::journal::types::JournalEncounterSearchParameters;
    /// # async fn example(wow: &ironforge::WorldOfWarcraftClient, params: &JournalEncounterSearchParameters) -> ironforge::Result<()> {
    /// let mut pages = wow.journal().encounter_search_pages(params).max_pages(2);
    /// while let Some(page) = pages.next_page().await? {
    ///     println!("Page {} of {}", page.page, page.page_count);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn encounter_search_pages(
        &self,
        options: &JournalEncounterSearchParameters,
    ) -> crate::SearchPaginator<'a, types::JournalEncounterSearchResponseItem> {
        Self::ENCOUNTER_SEARCH.pages(self.wow, self.encounter_search_query(options))
    }

    /// Fetch one typed page using custom Blizzard search fields and operators.
    pub async fn encounter_search_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::Result<JournalEncounterSearchResponse> {
        Self::ENCOUNTER_SEARCH.fetch(self.wow, query).await
    }

    /// Paginate a custom query. The paginator owns a copy of the query.
    pub fn encounter_search_pages_with(
        &self,
        query: &crate::SearchQuery,
    ) -> crate::SearchPaginator<'a, types::JournalEncounterSearchResponseItem> {
        Self::ENCOUNTER_SEARCH.pages(self.wow, query.clone())
    }

    const ENCOUNTER_SEARCH: super::search::SearchEndpoint = super::search::SearchEndpoint {
        document: "journal-encounter",
        namespace: crate::Namespace::Static,
    };

    fn encounter_search_query(
        &self,
        options: &JournalEncounterSearchParameters,
    ) -> crate::SearchQuery {
        super::SearchQuery::ordered(options._page, options.orderby.as_deref()).localized(
            "instance.name",
            options.instance_name.as_deref(),
            options.locale.as_deref(),
            self.wow.client.locale(),
        )
    }

    /// List an expansion's dungeons and raids.
    pub async fn expansion(
        &self,
        journal_expansion_id: u32,
    ) -> Result<JournalExpansionResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/journal-expansion/{journal_expansion_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List expansions represented in the journal.
    pub async fn expansion_index(
        &self,
    ) -> Result<JournalExpansionIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/journal-expansion/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Read an instance's encounters, location and difficulty modes.
    pub async fn instance(
        &self,
        journal_instance_id: u32,
    ) -> Result<JournalInstanceResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/journal-instance/{journal_instance_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// List journal instances, including dungeons and raids.
    pub async fn instance_index(
        &self,
    ) -> Result<JournalInstanceIndexResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/journal-instance/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch artwork for a journal instance.
    pub async fn instance_media(
        &self,
        journal_instance_id: u32,
    ) -> Result<JournalInstanceMediaResponse, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/media/journal-instance/{journal_instance_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use journal().encounter() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_journal_encounter(
        &self,
        journal_encounter_id: u32,
    ) -> Result<JournalEncounterResponse, BlizzardAPIClientError> {
        self.journal().encounter(journal_encounter_id).await
    }

    #[deprecated(
        note = "Use journal().encounter_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_journal_encounter_index(
        &self,
    ) -> Result<JournalEncounterIndexResponse, BlizzardAPIClientError> {
        self.journal().encounter_index().await
    }

    #[deprecated(
        note = "Use journal().encounter_search() instead. This method will be removed in v1.0.0."
    )]
    pub async fn journal_encounter_search(
        &self,
        options: &JournalEncounterSearchParameters,
    ) -> Result<JournalEncounterSearchResponse, BlizzardAPIClientError> {
        self.journal().encounter_search(options).await
    }

    #[deprecated(
        note = "Use journal().expansion() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_journal_expansion(
        &self,
        journal_expansion_id: u32,
    ) -> Result<JournalExpansionResponse, BlizzardAPIClientError> {
        self.journal().expansion(journal_expansion_id).await
    }

    #[deprecated(
        note = "Use journal().expansion_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_journal_expansion_index(
        &self,
    ) -> Result<JournalExpansionIndexResponse, BlizzardAPIClientError> {
        self.journal().expansion_index().await
    }

    #[deprecated(note = "Use journal().instance() instead. This method will be removed in v1.0.0.")]
    pub async fn get_journal_instance(
        &self,
        journal_instance_id: u32,
    ) -> Result<JournalInstanceResponse, BlizzardAPIClientError> {
        self.journal().instance(journal_instance_id).await
    }

    #[deprecated(
        note = "Use journal().instance_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_journal_instance_index(
        &self,
    ) -> Result<JournalInstanceIndexResponse, BlizzardAPIClientError> {
        self.journal().instance_index().await
    }

    #[deprecated(
        note = "Use journal().instance_media() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_journal_instance_media(
        &self,
        journal_instance_id: u32,
    ) -> Result<JournalInstanceMediaResponse, BlizzardAPIClientError> {
        self.journal().instance_media(journal_instance_id).await
    }
}
