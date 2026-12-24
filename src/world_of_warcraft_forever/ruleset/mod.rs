//! Discover the rulesets available in this region.
pub mod types;
use self::types::{Ruleset, RulesetIndex};

crate::wow_common::resource!(super::WorldOfWarcraftForeverClient, RulesetApi, rulesets);

impl RulesetApi<'_> {
    /// List ruleset IDs and links. Available IDs can vary by region.
    pub async fn index(&self) -> crate::Result<RulesetIndex> {
        self.wow.dynamic("/data/wow/ruleset/index".into()).await
    }

    /// Look up a ruleset's status and auction house link.
    pub async fn get(&self, ruleset_id: u32) -> crate::Result<Ruleset> {
        self.wow
            .dynamic(format!("/data/wow/ruleset/{ruleset_id}"))
            .await
    }
}
