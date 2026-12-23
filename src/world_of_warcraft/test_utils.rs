
use crate::{
    api_client::{BlizzardAPIClient, Locale, Region},
    world_of_warcraft::WorldOfWarcraftClient,
};
use dotenvy::dotenv;
use std::env;

pub fn create_test_client() -> WorldOfWarcraftClient {
    dotenv().ok();

    let blizzard_client = BlizzardAPIClient::builder()
        .client_id(env::var("BLIZZARD_CLIENT_ID").expect("BLIZZARD_CLIENT_ID is not set."))
        .client_secret(
            env::var("BLIZZARD_CLIENT_SECRET").expect("BLIZZARD_CLIENT_SECRET is not set."),
        )
        .region(Region::US)
        .locale(Locale::en_US)
        .build()
        .expect("Failed to create BlizzardAPIClient");

    WorldOfWarcraftClient::get(blizzard_client)
}

#[track_caller]
pub fn assert_success<T>(result: &Result<T, crate::error::BlizzardAPIClientError>, endpoint: &str) {
    assert!(
        result.is_ok(),
        "{endpoint} failed: {:?}",
        result.as_ref().err()
    );
}
