//! WoW account data for the user who granted `wow.profile`.
pub mod types;

use super::WorldOfWarcraftClient;
use crate::{Result, UserToken};
use types::{AccountProfile, ProtectedCharacter};

/// A single user's account view. It shares application quotas and connections.
/// Obtain a new grant on expiry or revocation.
#[derive(Clone, Copy)]
pub struct AccountApi<'a> {
    wow: &'a WorldOfWarcraftClient,
    token: &'a UserToken,
}

impl WorldOfWarcraftClient {
    /// Access the account associated with this user token.
    pub fn account<'a>(&'a self, token: &'a UserToken) -> AccountApi<'a> {
        AccountApi { wow: self, token }
    }
}

impl AccountApi<'_> {
    /// List the user's WoW accounts and characters in the configured region.
    pub async fn summary(&self) -> Result<AccountProfile> {
        self.wow
            .client
            .account_request("/profile/user/wow".into(), self.token)
            .await
    }

    /// Fetch protected details by the realm and character IDs from the summary.
    pub async fn protected_character(
        &self,
        realm_id: u32,
        character_id: u64,
    ) -> Result<ProtectedCharacter> {
        self.wow
            .client
            .account_request(
                format!("/profile/user/wow/protected-character/{realm_id}-{character_id}"),
                self.token,
            )
            .await
    }
}

impl AccountApi<'_> {
    /// Discover collection links for this account.
    pub async fn collections(&self) -> Result<types::CollectionsIndex> {
        self.wow
            .client
            .account_request("/profile/user/wow/collections".into(), self.token)
            .await
    }

    /// Fetch collected decor and quantities.
    pub async fn decor(&self) -> Result<types::DecorCollection> {
        self.collection("decor").await
    }

    /// Fetch heirlooms and upgrade levels.
    pub async fn heirlooms(&self) -> Result<types::HeirloomCollection> {
        self.collection("heirlooms").await
    }

    /// Fetch the account's mounts.
    pub async fn mounts(&self) -> Result<types::MountCollection> {
        self.collection("mounts").await
    }

    /// Fetch the account's battle pets.
    pub async fn pets(&self) -> Result<types::PetCollection> {
        self.collection("pets").await
    }

    /// Fetch the account's toys.
    pub async fn toys(&self) -> Result<types::ToyCollection> {
        self.collection("toys").await
    }

    /// Fetch unlocked appearance sets and slots.
    pub async fn transmogs(&self) -> Result<types::TransmogCollection> {
        self.collection("transmogs").await
    }

    async fn collection<T: serde::de::DeserializeOwned>(&self, kind: &str) -> Result<T> {
        self.wow
            .client
            .account_request(format!("/profile/user/wow/collections/{kind}"), self.token)
            .await
    }
}
