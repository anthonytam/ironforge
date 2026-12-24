pub mod types;

use self::types::{
    ModifiedCraftingCategory, ModifiedCraftingCategoryIndex, ModifiedCraftingIndex,
    ModifiedCraftingReagentSlotType, ModifiedCraftingReagentSlotTypeIndex,
};
use super::WorldOfWarcraftClient;
use crate::api_client::{ApiRequestHelper, BlizzardAPIClientError};

resource!(ModifiedCraftingApi, modified_crafting);

impl ModifiedCraftingApi<'_> {
    /// Discover crafting category and reagent slot type indexes.
    pub async fn index(&self) -> Result<ModifiedCraftingIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/modified-crafting/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// List modified crafting categories.
    pub async fn category_index(
        &self,
    ) -> Result<ModifiedCraftingCategoryIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/modified-crafting/category/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// List modified crafting reagent slot types.
    pub async fn reagent_slot_type_index(
        &self,
    ) -> Result<ModifiedCraftingReagentSlotTypeIndex, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                "/data/wow/modified-crafting/reagent-slot-type/index".to_string(),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a crafting category by ID. Some categories lack a display name.
    pub async fn category(
        &self,
        category_id: u32,
    ) -> Result<ModifiedCraftingCategory, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/modified-crafting/category/{category_id}"),
                crate::Namespace::Static,
            )
            .await
    }

    /// Fetch a reagent slot type by ID.
    pub async fn reagent_slot_type(
        &self,
        slot_type_id: u32,
    ) -> Result<ModifiedCraftingReagentSlotType, BlizzardAPIClientError> {
        self.wow
            .client
            .request_and_deserialize(
                format!("/data/wow/modified-crafting/reagent-slot-type/{slot_type_id}"),
                crate::Namespace::Static,
            )
            .await
    }
}

// Remove this compatibility impl in v1.0.0.
impl WorldOfWarcraftClient {
    #[deprecated(
        note = "Use modified_crafting().index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_modified_crafting_index(
        &self,
    ) -> Result<ModifiedCraftingIndex, BlizzardAPIClientError> {
        self.modified_crafting().index().await
    }

    #[deprecated(
        note = "Use modified_crafting().category_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_modified_crafting_category_index(
        &self,
    ) -> Result<ModifiedCraftingCategoryIndex, BlizzardAPIClientError> {
        self.modified_crafting().category_index().await
    }

    #[deprecated(
        note = "Use modified_crafting().reagent_slot_type_index() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_modified_crafting_reagent_slot_type_index(
        &self,
    ) -> Result<ModifiedCraftingReagentSlotTypeIndex, BlizzardAPIClientError> {
        self.modified_crafting().reagent_slot_type_index().await
    }

    #[deprecated(
        note = "Use modified_crafting().category() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_modified_crafting_category(
        &self,
        category_id: u32,
    ) -> Result<ModifiedCraftingCategory, BlizzardAPIClientError> {
        self.modified_crafting().category(category_id).await
    }

    #[deprecated(
        note = "Use modified_crafting().reagent_slot_type() instead. This method will be removed in v1.0.0."
    )]
    pub async fn get_modified_crafting_reagent_slot_type(
        &self,
        slot_type_id: u32,
    ) -> Result<ModifiedCraftingReagentSlotType, BlizzardAPIClientError> {
        self.modified_crafting()
            .reagent_slot_type(slot_type_id)
            .await
    }
}
