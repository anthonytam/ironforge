//! Synthetic public Profile API shapes. No live character data is needed.
use serde_json::{Value, from_value, json};

fn link() -> Value {
    json!({"href":"https://example.invalid/resource"})
}

fn reference() -> Value {
    json!({"key":link(),"name":"Example","id":1})
}

fn character() -> Value {
    json!({"key":link(),"name":"Example","id":2,
        "realm":{"key":link(),"id":3,"name":"Example","slug":"example"}})
}

#[test]
fn guild_roster_is_separate_and_activity_can_be_empty() {
    use ironforge::world_of_warcraft::guild::types::{
        GuildActivityResponse, GuildResponse, GuildRosterResponse,
    };
    let links = json!({"self":link()});
    let mut guild = character();
    guild["slug"] = json!("example");
    guild["faction"] = json!({"type":"A","name":"A"});
    let color = json!({"id":2,"rgba":{"r":2,"g":3,"b":4,"a":0.5}});
    let summary:GuildResponse=from_value(json!({
        "_links":links,"id":2,"name":"Example","realm":guild["realm"],"faction":{"type":"A","name":"A"},
        "crest":{"background":{"color":color},"emblem":{"id":3,"media":{"id":4,"key":link()},"color":color}},
        "member_count":1,"roster":link(),"achievements":link(),"achievement_points":7,"created_timestamp":1
    })).unwrap();
    let compact = json!({"key":link(),"id":4});
    let roster: GuildRosterResponse = from_value(json!({
        "_links":links,"guild":guild,"members":[{"rank":1,"character":{
            "id":4,"name":"Example","level":10,"key":link(),"slug":"sample","faction":{"type":"A"},"realm":{"key":link(),"id":3,"slug":"example"},
            "playable_class":compact,"playable_race":compact
        }}]
    }))
    .unwrap();
    assert_eq!(summary.member_count as usize, roster.members.len());
    assert_eq!(summary.crest.unwrap().emblem.unwrap().color.rgba.a, 0.5);
    assert_eq!(roster.guild.slug.as_deref(), Some("example"));
    assert_eq!(roster.guild.faction.unwrap().name, "A");
    assert_eq!(roster.members[0].character.slug.as_deref(), Some("sample"));
    assert!(
        roster.members[0]
            .character
            .faction
            .as_ref()
            .unwrap()
            .name
            .is_none()
    );
    assert!(roster.members[0].joined_timestamp.is_none());
    let activity: GuildActivityResponse =
        from_value(json!({"_links":links,"guild":guild})).unwrap();
    assert!(activity.activities.is_empty());
}

#[test]
fn achievements_preserve_unfinished_criteria_and_fractional_statistics() {
    use ironforge::world_of_warcraft::{
        character_achievements::types::{
            CharacterAchievement, CharacterAchievementStatisticsResponse,
        },
        guild::types::GuildAchievementsResponse,
    };
    let achievement =
        json!({"id":1,"achievement":reference(),"criteria":{"id":3,"is_completed":false}});
    let entry: CharacterAchievement = from_value(achievement.clone()).unwrap();
    assert!(entry.criteria.unwrap().amount.is_none());
    let summary:GuildAchievementsResponse=from_value(json!({
        "_links":{"self":link()},"guild":character(),"total_quantity":0,"total_points":0,
        "achievements":[achievement],"category_progress":[],"recent_events":[{"achievement":reference(),"timestamp":2}]
    })).unwrap();
    assert!(summary.achievements[0].completed_timestamp.is_none());
    assert!(summary.recent_activity[0].character.is_none());
    let stats: CharacterAchievementStatisticsResponse = from_value(json!({
        "_links":{"self":link()},"character":character(),"categories":[{"name":"Example",
        "statistics":[{"id":1,"name":"Example","quantity":3.5,"last_updated_timestamp":1}]}]
    }))
    .unwrap();
    assert_eq!(stats.categories[0].statistics[0].quantity, 3.5);
}

#[test]
fn profile_links_use_resource_names_and_class_specific_links_can_be_absent() {
    use ironforge::world_of_warcraft::{
        character_profile::types::CharacterProfileResponse, character_titles::types::CharacterTitle,
    };
    let kind = json!({"type":"EXAMPLE","name":"Example"});
    let mut data = json!({
        "_links":{"self":link()},"id":1,"name":"Example","gender":kind,"faction":kind,
        "race":reference(),"character_class":reference(),"active_spec":reference(),
        "realm":character()["realm"],"level":1,"experience":0,"achievement_points":0,
        "last_login_timestamp":1,"average_item_level":1,"equipped_item_level":1
    });
    for key in [
        "appearance",
        "achievements",
        "collections",
        "encounters",
        "equipment",
        "media",
        "mythic_keystone_profile",
        "professions",
        "pvp_summary",
        "quests",
        "reputations",
        "specializations",
        "statistics",
        "titles",
    ] {
        data[key] = json!({"href":format!("https://example.invalid/{key}")});
    }
    data["covenant_progress"] =
        json!({"chosen_covenant":reference(),"renown_level":10,"soulbinds":link()});
    data["is_remix"] = json!(false);
    let profile: CharacterProfileResponse = from_value(data).unwrap();
    assert_eq!(profile.covenant_progress.unwrap().renown_level, 10);
    assert_eq!(profile.is_remix, Some(false));
    assert!(profile.character_equipment.href.ends_with("/equipment"));
    assert!(profile.character_hunter_pets.is_none() && profile.character_soulbinds.is_none());
    let title: CharacterTitle = from_value(reference()).unwrap();
    assert!(title.display_string.is_none());
}

#[test]
fn equipment_accepts_compact_item_links_and_empty_sockets() {
    use ironforge::world_of_warcraft::character_equipment::types::CharacterEquippedItem;
    let kind = json!({"type":"EXAMPLE","name":"Example"});
    let item = json!({"key":link(),"id":9});
    let equipped: CharacterEquippedItem = from_value(json!({
        "item":item,"name":"Example","slot":kind,"quantity":1,"context":2,"quality":kind,
        "media":item,"item_class":reference(),"item_subclass":reference(),"inventory_type":kind,
        "binding":kind,"level":{"value":1,"display_string":"1"},"sockets":[{"socket_type":kind}],
        "modified_crafting_stat":[{"id":4,"type":"HASTE","name":"Haste"}],
        "transmog":{"item":reference(),"display_string":"Example","item_modified_appearance_id":2,
            "second_item":reference(),"second_item_modified_appearance_id":3},
        "name_description":{"display_string":"Example","color":{"r":1,"g":2,"b":3,"a":1.0}},
        "requirements":{"playable_classes":{"links":[reference()],"display_string":"Example"}}
    }))
    .unwrap();
    assert_eq!(equipped.modified_crafting_stat[0].stat_type, "HASTE");
    assert_eq!(equipped.transmog.unwrap().second_item.unwrap().id, 1);
    assert_eq!(equipped.media.id, 9);
    assert!(equipped.item.name.is_none() && equipped.sockets[0].item.is_none());
    let classes = equipped.requirements.unwrap().playable_classes.unwrap();
    assert_eq!(classes.playable_classes[0].id, 1);
}

#[test]
fn collection_links_and_individual_summaries_have_different_shapes() {
    use ironforge::world_of_warcraft::character_collections::types::{
        CharacterCollectionsIndexResponse, CharacterHeirloomsCollectionSummaryResponse,
        CharacterPetsCollectionSummaryResponse, CharacterToysCollectionSummaryResponse,
    };
    let links = json!({"self":link()});
    let index: CharacterCollectionsIndexResponse = from_value(json!({
        "_links":links,"character":character(),"mounts":link(),"pets":link(),"toys":link(),
        "heirlooms":link(),"transmogs":link(),"decors":link()
    }))
    .unwrap();
    assert_eq!(index.collections.transmog.href, link()["href"]);
    let pets: CharacterPetsCollectionSummaryResponse = from_value(json!({"_links":links,"pets":[{
        "species":reference(),"level":2,"quality":{"type":"RARE","name":"Rare"},"id":5,
        "stats":{"breed_id":1,"health":10,"power":2,"speed":3}
    }]}))
    .unwrap();
    assert!(pets.pets[0].stats.species_id.is_none());
    let toys: CharacterToysCollectionSummaryResponse = from_value(json!({
        "_links":links,"toys":[{"toy":reference()}]
    }))
    .unwrap();
    assert_eq!(toys.toys[0].toy.id, 1);
    let heirlooms: CharacterHeirloomsCollectionSummaryResponse = from_value(json!({
        "_links":links,"heirlooms":[{"heirloom":reference(),"upgrade":{"level":2}}]
    }))
    .unwrap();
    assert_eq!(heirlooms.heirlooms[0].upgrade.level, 2);
}

#[test]
fn character_progress_supports_renown_and_untiered_professions() {
    use ironforge::world_of_warcraft::{
        character_professions::types::CharacterProfession,
        character_quests::types::CharacterCompletedQuest,
        character_reputations::types::CharacterReputationStanding,
    };
    let standing: CharacterReputationStanding = from_value(json!({
        "raw":100,"value":100,"max":200,"name":"Example","renown_level":1
    }))
    .unwrap();
    assert_eq!((standing.tier, standing.renown_level), (None, Some(1)));
    let quest: CharacterCompletedQuest = from_value(reference()).unwrap();
    assert_eq!(quest.completed_timestamp, None);
    let profession: CharacterProfession = from_value(json!({
        "profession":reference(),"skill_points":5,"max_skill_points":10
    }))
    .unwrap();
    assert_eq!(profession.skill_points, Some(5));
    assert!(profession.tiers.is_empty());
    let tiered:CharacterProfession=from_value(json!({
        "profession":reference(),"tiers":[{"tier":{"name":"Example","id":3},"skill_points":1,"max_skill_points":9}]
    })).unwrap();
    assert!(tiered.tiers[0].known_recipes.is_empty());
}

#[test]
fn character_activity_can_omit_difficulty_rating_and_brackets() {
    use ironforge::world_of_warcraft::{
        character_encounters::types::{CharacterDungeonDifficulty, CharacterDungeonsResponse},
        character_mythic_keystone_profile::types::{
            CharacterMythicKeystoneProfileIndexResponse,
            CharacterMythicKeystoneSeasonDetailsResponse,
        },
        character_pvp::types::CharacterPvpSummaryResponse,
    };
    let links = json!({"self":link()});
    let dungeons: CharacterDungeonsResponse =
        from_value(json!({"_links":links,"expansions":[]})).unwrap();
    assert!(dungeons.character.is_none());
    let difficulty: CharacterDungeonDifficulty = from_value(json!({})).unwrap();
    assert!(difficulty.difficulty_type.is_none());
    let index:CharacterMythicKeystoneProfileIndexResponse=from_value(json!({
        "_links":links,"character":character(),"current_period":{"period":reference()},"seasons":[reference()]
    })).unwrap();
    assert!(index.current_mythic_rating.is_none());
    let season: CharacterMythicKeystoneSeasonDetailsResponse = from_value(json!({
        "_links":links,"character":character(),"season":reference()
    }))
    .unwrap();
    assert!(season.weekly_runs.is_empty());
    let pvp: CharacterPvpSummaryResponse = from_value(json!({
        "_links":links,"character":character(),"honor_level":2,"honorable_kills":123,
        "pvp_map_statistics":[{"world_map":{"id":42,"name":"Example"},
            "match_statistics":{"played":3,"won":2,"lost":1}}]
    }))
    .unwrap();
    assert!(pvp.brackets.is_empty());
    assert_eq!(pvp.honorable_kills, 123);
    assert_eq!(pvp.pvp_map_statistics[0].match_statistics.won, 2);
}

#[test]
fn specialization_loadouts_keep_selected_ranks_and_hero_trees() {
    use ironforge::world_of_warcraft::character_specializations::types::CharacterSpecializationsSummaryResponse;
    let summary:CharacterSpecializationsSummaryResponse=from_value(json!({
        "_links":{"self":link()},"character":character(),"active_specialization":reference(),
        "active_hero_talent_tree":reference(),
        "specializations":[{"specialization":reference(),"loadouts":[{
            "is_active":true,"talent_loadout_code":"example",
            "selected_class_talent_tree":{"key":link(),"name":"Example"},
            "selected_hero_talent_tree":reference(),
            "selected_class_talents":[{"id":1,"rank":2}],
            "selected_hero_talents":[{"id":2,"rank":1,"default_points":1,
                "tooltip":{"talent":reference(),"spell_tooltip":{"spell":reference(),"cast_time":"Instant"}}}]
        }]}]
    })).unwrap();
    let loadout = &summary.specializations[0].loadouts[0];
    assert_eq!(loadout.selected_class_talents[0].rank, 2);
    assert_eq!(loadout.selected_hero_talents[0].default_points, Some(1));
    assert!(loadout.selected_hero_talents[0].tooltip.is_some());
    assert_eq!(
        loadout.selected_class_talent_tree.as_ref().unwrap().id,
        None
    );
}

#[test]
fn combat_statistics_expose_attributes_ratings_and_fractional_values() {
    use ironforge::world_of_warcraft::character_statistics::types::CharacterStatisticsSummaryResponse;
    let summary: CharacterStatisticsSummaryResponse = from_value(json!({
        "_links":{"self":link()},"character":character(),"health":400,"power":100,
        "power_type":reference(),"strength":{"base":2,"effective":9},
        "speed":{"rating_normalized":0,"rating_bonus":0.0},
        "spell_crit":{"rating_normalized":10,"rating_bonus":2.5,"value":12.5},
        "main_hand_dps":30.5
    }))
    .unwrap();
    assert_eq!(summary.strength.unwrap().effective, 9);
    assert_eq!(summary.speed.unwrap().value, None);
    assert_eq!(summary.spell_crit.unwrap().value, Some(12.5));
    assert_eq!(summary.main_hand_dps, Some(30.5));
}

#[test]
fn populated_profiles_keep_bracket_stats_soulbind_traits_and_activity() {
    use ironforge::world_of_warcraft::{
        character_pvp::types::CharacterPvpBracketStatisticsResponse,
        character_soulbinds::types::CharacterSoulbindsResponse,
        guild::types::GuildActivityResponse,
    };
    let profiles: Value =
        serde_json::from_str(include_str!("fixtures/retail_profiles.json")).unwrap();
    let response = |path: &str| {
        let mut body = profiles[path]["body"].clone();
        body["_links"] = json!({"self":link()});
        body
    };
    let pvp: CharacterPvpBracketStatisticsResponse = from_value(response(
        "/profile/wow/character/sample-realm/hero/pvp-bracket/3v3",
    ))
    .unwrap();
    assert_eq!(pvp.bracket.bracket_type, "ARENA_3v3");
    assert!(pvp.tier.name.is_none());
    assert_eq!(pvp.rating, 1700);
    let summary: ironforge::world_of_warcraft::character_pvp::types::CharacterPvpSummaryResponse =
        from_value(response(
            "/profile/wow/character/sample-realm/hero/pvp-summary",
        ))
        .unwrap();
    assert!(!summary.brackets[0].href.is_empty());
    assert_eq!(pvp.weekly_match_statistics.won, 7);
    let binds: CharacterSoulbindsResponse = from_value(response(
        "/profile/wow/character/sample-realm/hero/soulbinds",
    ))
    .unwrap();
    assert!(binds.soulbinds[0].is_active);
    assert!(!binds.soulbinds[1].is_active);
    assert!(binds.soulbinds[1].traits.is_empty());
    let conduit = &binds.soulbinds[0].traits[1];
    assert!(conduit.trait_info.is_none());
    let socket = conduit
        .conduit_socket
        .as_ref()
        .unwrap()
        .socket
        .as_ref()
        .unwrap();
    assert_eq!((socket.rank, socket.conduit.id), (2, 17));
    assert_eq!(
        binds.soulbinds[0].traits[0].trait_info.as_ref().unwrap().id,
        17
    );
    let activity: GuildActivityResponse = from_value(response(
        "/data/wow/guild/sample-realm/sample-guild/activity",
    ))
    .unwrap();
    assert_eq!(
        activity.activities[0].activity.activity_type,
        "CHARACTER_ACHIEVEMENT"
    );
    assert_eq!(activity.activities[0].timestamp, 1_700_000_000_000);
    assert_eq!(
        activity.activities[0]
            .character_achievement
            .as_ref()
            .unwrap()
            .achievement
            .id,
        17
    );
}
