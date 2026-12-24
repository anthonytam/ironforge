#![cfg(any(feature = "wow-classic", feature = "wow-forever"))]
use ironforge::{BlizzardAPIClient, Locale, Region};

#[test]
fn views_keep_the_configured_region_and_locale() {
    let client = BlizzardAPIClient::builder()
        .client_id("example")
        .client_secret("example")
        .region(Region::EU)
        .locale(Locale::fr_FR)
        .build()
        .unwrap();
    let check = |view: &BlizzardAPIClient| {
        assert_eq!(view.region(), Region::EU);
        assert_eq!(view.locale(), Locale::fr_FR);
    };
    #[cfg(feature = "wow-classic")]
    {
        let progression = client.world_of_warcraft_classic();
        let era = client.world_of_warcraft_classic_era();
        assert_eq!(
            progression.version(),
            ironforge::ClassicVersion::Progression
        );
        assert_eq!(era.version(), ironforge::ClassicVersion::Era);
        check(&progression.client);
        check(&era.client);
    }
    #[cfg(feature = "wow-forever")]
    check(&client.world_of_warcraft_forever().client);
}
