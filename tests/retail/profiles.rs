use super::Report;
use crate::{
    checked,
    support::{client, send},
};
use ironforge::{Error, Locale, Region, WorldOfWarcraftClient};
use std::env;
use url::Url;

struct Target {
    realm: String,
    slug: String,
}

impl Target {
    fn configured(key: &str) -> Option<Self> {
        let value = env::var(key).ok()?;
        let (realm, slug) = value.split_once('/').expect("Expected realm/slug");
        assert!(
            [realm, slug].iter().all(|s| !s.is_empty()
                && s.chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '-' | '\''))),
            "Invalid realm or slug"
        );
        Some(Self {
            realm: realm.into(),
            slug: slug.into(),
        })
    }
}

fn last_segment(link: &str) -> Option<String> {
    let url = Url::parse(link).ok()?;
    url.path_segments()?
        .next_back()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

async fn discover(wow: &WorldOfWarcraftClient) -> Target {
    let seasons = wow.pvp_seasons();
    let season = checked("profile season", seasons.index())
        .await
        .current_season
        .id;
    let boards = checked("profile brackets", seasons.pvp_leaderboard_index(season)).await;
    let bracket = boards
        .leaderboards
        .iter()
        .filter_map(|b| last_segment(&b.key.href))
        .find(|slug| slug.starts_with("shuffle-hunter-"))
        .expect("No hunter leaderboard. Set BLIZZARD_TEST_CHARACTER");
    let board = checked(
        "hunter leaderboard",
        seasons.pvp_leaderboard(season, &bracket),
    )
    .await;
    // A transferred character may still be listed. Bound the discovery work.
    for entry in board.entries.iter().take(3) {
        let realm = &entry.character.realm.slug;
        let slug = entry.character.name.to_lowercase();
        match send(wow.character_profile().summary(realm, &slug)).await {
            Ok(profile) if profile.guild.is_some() => {
                return Target {
                    realm: realm.clone(),
                    slug,
                };
            }
            Ok(_) | Err(Error::EndpointNotFoundError(_)) => continue,
            Err(_) => panic!("Character discovery failed"),
        }
    }
    panic!(
        "No suitable character in three entries. Set BLIZZARD_TEST_CHARACTER and BLIZZARD_TEST_GUILD"
    )
}

#[tokio::test]
#[ignore = "requires application credentials"]
async fn public_profiles() {
    let wow = client(Region::US, Locale::en_US);
    let configured = Target::configured("BLIZZARD_TEST_CHARACTER");
    let allow_missing = configured.is_none() && env::var_os("BLIZZARD_STRICT_PROFILES").is_none();
    let target = match configured {
        Some(target) => target,
        None => discover(&wow).await,
    };
    let (realm, name) = (&target.realm, &target.slug);
    let mut report = Report::default();

    macro_rules! character {
        ($resource:ident.$method:ident) => {
            Box::pin(async {
                report
                    .read(
                        concat!(stringify!($resource), ".", stringify!($method)),
                        wow.$resource().$method(realm, name),
                    )
                    .await
            })
            .await
        };
    }
    let profile = character!(character_profile.summary).expect("Character profile unavailable");
    let status = character!(character_profile.status).expect("Character status unavailable");
    assert!(status.is_valid && status.id == profile.id);
    character!(character_achievements.summary);
    character!(character_achievements.statistics);
    character!(character_appearance.summary);
    character!(character_collections.index);
    character!(character_collections.decor_collection_summary);
    character!(character_collections.transmog_collection_summary);
    character!(character_collections.heirlooms_collection_summary);
    character!(character_collections.mounts_collection_summary);
    character!(character_collections.pets_collection_summary);
    character!(character_collections.toys_collection_summary);
    character!(character_encounters.summary);
    character!(character_encounters.dungeons);
    character!(character_encounters.raids);
    character!(character_equipment.summary);
    character!(character_media.summary);
    character!(character_professions.summary);
    character!(character_pvp.summary);
    character!(character_quests.get);
    character!(character_quests.completed_quests);
    character!(character_reputations.summary);
    character!(character_specializations.summary);
    character!(character_statistics.summary);
    character!(character_titles.summary);
    if let Some(index) = character!(character_mythic_keystone_profile.index)
        && let Some(season) = index.seasons.first()
    {
        report
            .read(
                "character keystone season",
                wow.character_mythic_keystone_profile()
                    .mythic_keystone_season_details(realm, name, season.id),
            )
            .await;
    }

    let guild = Target::configured("BLIZZARD_TEST_GUILD").unwrap_or_else(|| {
        let reference = profile
            .guild
            .expect("Set BLIZZARD_TEST_GUILD for an unguilded character");
        Target {
            realm: reference.realm.slug,
            slug: last_segment(&reference.key.href).expect("missing guild slug"),
        }
    });
    let guilds = wow.guilds();
    let (r, g) = (&guild.realm, &guild.slug);
    report.read("guild", guilds.get(r, g)).await;
    report
        .read("guild achievements", guilds.achievements(r, g))
        .await;
    if let Some(activity) = report.read("guild activity", guilds.activity(r, g)).await {
        eprintln!(
            "Populated activity sample: {}",
            !activity.activities.is_empty()
        );
    }
    report.read("guild roster", guilds.roster(r, g)).await;

    // Only check a numbered house when the caller supplies a known sample.
    let house = env::var("BLIZZARD_TEST_HOUSE").ok();
    if let Some(number) = &house {
        let number = number.parse().expect("Invalid house number");
        report
            .read("house", wow.character_houses().summary(realm, name, number))
            .await;
    }
    let bracket = env::var("BLIZZARD_TEST_BRACKET").unwrap_or_else(|_| "3v3".into());
    assert!(
        bracket
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && !bracket.is_empty()
    );
    report
        .sample(
            "bracket",
            wow.character_pvp()
                .bracket_statistics(realm, name, &bracket),
            allow_missing && env::var_os("BLIZZARD_TEST_BRACKET").is_none(),
        )
        .await;
    character!(character_hunter_pets.summary);
    report
        .sample(
            "soulbinds",
            wow.character_soulbinds().get(realm, name),
            allow_missing && profile.character_soulbinds.is_none(),
        )
        .await;
    report.finish(34 + usize::from(house.is_some()));
}
