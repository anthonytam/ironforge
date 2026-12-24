use super::*;

contracts! { "retail_profiles.json", 44,
    account(wow) {
        "/profile/user/wow" => wow.account(&user()).summary();
        "/profile/user/wow/protected-character/17-5000000000" => wow.account(&user()).protected_character(17, 5000000000);
        "/profile/user/wow/collections" => wow.account(&user()).collections();
        "/profile/user/wow/collections/decor" => wow.account(&user()).decor();
        "/profile/user/wow/collections/heirlooms" => wow.account(&user()).heirlooms();
        "/profile/user/wow/collections/mounts" => wow.account(&user()).mounts();
        "/profile/user/wow/collections/pets" => wow.account(&user()).pets();
        "/profile/user/wow/collections/toys" => wow.account(&user()).toys();
        "/profile/user/wow/collections/transmogs" => wow.account(&user()).transmogs();
    }
    character_achievements(wow) {
        "/profile/wow/character/sample-realm/hero/achievements" => wow.character_achievements().summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/achievements/statistics" => wow.character_achievements().statistics("sample-realm", "hero");
    }
    character_appearance(wow) {
        "/profile/wow/character/sample-realm/hero/appearance" => wow.character_appearance().summary("sample-realm", "hero");
    }
    character_collections(wow) {
        "/profile/wow/character/sample-realm/hero/collections/decor" => wow.character_collections().decor_collection_summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections/transmogs" => wow.character_collections().transmog_collection_summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections" => wow.character_collections().index("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections/heirlooms" => wow.character_collections().heirlooms_collection_summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections/mounts" => wow.character_collections().mounts_collection_summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections/pets" => wow.character_collections().pets_collection_summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections/toys" => wow.character_collections().toys_collection_summary("sample-realm", "hero");
    }
    character_encounters(wow) {
        "/profile/wow/character/sample-realm/hero/encounters" => wow.character_encounters().summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/encounters/dungeons" => wow.character_encounters().dungeons("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/encounters/raids" => wow.character_encounters().raids("sample-realm", "hero");
    }
    character_equipment(wow) {
        "/profile/wow/character/sample-realm/hero/equipment" => wow.character_equipment().summary("sample-realm", "hero");
    }
    character_houses(wow) {
        "/profile/wow/character/sample-realm/hero/house/house-1" => wow.character_houses().summary("sample-realm", "hero", 1);
    }
    character_hunter_pets(wow) {
        "/profile/wow/character/sample-realm/hero/hunter-pets" => wow.character_hunter_pets().summary("sample-realm", "hero");
    }
    character_media(wow) {
        "/profile/wow/character/sample-realm/hero/character-media" => wow.character_media().summary("sample-realm", "hero");
    }
    character_mythic_keystone_profile(wow) {
        "/profile/wow/character/sample-realm/hero/mythic-keystone-profile" => wow.character_mythic_keystone_profile().index("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/mythic-keystone-profile/season/41" => wow.character_mythic_keystone_profile().mythic_keystone_season_details("sample-realm", "hero", 41);
    }
    character_professions(wow) {
        "/profile/wow/character/sample-realm/hero/professions" => wow.character_professions().summary("sample-realm", "hero");
    }
    character_profile(wow) {
        "/profile/wow/character/sample-realm/hero" => wow.character_profile().summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/status" => wow.character_profile().status("sample-realm", "hero");
    }
    character_pvp(wow) {
        "/profile/wow/character/sample-realm/hero/pvp-bracket/3v3" => wow.character_pvp().bracket_statistics("sample-realm", "hero", "3v3");
        "/profile/wow/character/sample-realm/hero/pvp-summary" => wow.character_pvp().summary("sample-realm", "hero");
    }
    character_quests(wow) {
        "/profile/wow/character/sample-realm/hero/quests" => wow.character_quests().get("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/quests/completed" => wow.character_quests().completed_quests("sample-realm", "hero");
    }
    character_reputations(wow) {
        "/profile/wow/character/sample-realm/hero/reputations" => wow.character_reputations().summary("sample-realm", "hero");
    }
    character_soulbinds(wow) {
        "/profile/wow/character/sample-realm/hero/soulbinds" => wow.character_soulbinds().get("sample-realm", "hero");
    }
    character_specializations(wow) {
        "/profile/wow/character/sample-realm/hero/specializations" => wow.character_specializations().summary("sample-realm", "hero");
    }
    character_statistics(wow) {
        "/profile/wow/character/sample-realm/hero/statistics" => wow.character_statistics().summary("sample-realm", "hero");
    }
    character_titles(wow) {
        "/profile/wow/character/sample-realm/hero/titles" => wow.character_titles().summary("sample-realm", "hero");
    }
    guilds(wow) {
        "/data/wow/guild/sample-realm/sample-guild" => wow.guilds().get("sample-realm", "sample-guild");
        "/data/wow/guild/sample-realm/sample-guild/activity" => wow.guilds().activity("sample-realm", "sample-guild");
        "/data/wow/guild/sample-realm/sample-guild/achievements" => wow.guilds().achievements("sample-realm", "sample-guild");
        "/data/wow/guild/sample-realm/sample-guild/roster" => wow.guilds().roster("sample-realm", "sample-guild");
    }
}
