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
