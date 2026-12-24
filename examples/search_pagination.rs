//! Read two small pages of public realm data in ascending ID order.
use ironforge::{
    BlizzardAPIClient, Region, world_of_warcraft::realm::types::RealmSearchParameters,
};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = BlizzardAPIClient::builder()
        .client_id(env::var("BLIZZARD_CLIENT_ID")?)
        .client_secret(env::var("BLIZZARD_CLIENT_SECRET")?)
        .region(Region::US)
        .build()?;
    let wow = client.world_of_warcraft();
    let params = RealmSearchParameters {
        timezone: Some("America/New_York".into()),
        orderby: Some("id:asc".into()),
        ..Default::default()
    };

    let mut pages = wow.realms().search_pages(&params).page_size(3).max_pages(2);
    while let Some(page) = pages.next_page().await? {
        println!("Page {} of {}", page.page, page.page_count);
        if page.result_count_capped == Some(true) {
            println!("Blizzard capped this search. Narrow the filters for more specific results.");
        }
        for hit in page.results {
            println!("{} (ID {})", hit.data.slug, hit.data.id);
        }
    }
    println!("Fetched {} pages", pages.pages_fetched());
    Ok(())
}
