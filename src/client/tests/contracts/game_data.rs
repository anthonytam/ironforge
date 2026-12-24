use super::*;

contracts! { "retail_game_data.json", 161,
    achievements(wow) {
        "/data/wow/achievement/index" => wow.achievements().index();
        "/data/wow/achievement/17" => wow.achievements().get(17);
        "/data/wow/media/achievement/17" => wow.achievements().media(17);
        "/data/wow/achievement-category/index" => wow.achievements().categories_index();
        "/data/wow/achievement-category/17" => wow.achievements().category(17);
    }
    auction_house(wow) {
        "/data/wow/connected-realm/17/auctions" => wow.auction_house().auctions(17);
        "/data/wow/auctions/commodities" => wow.auction_house().commodities();
    }
    azerite_essences(wow) {
        "/data/wow/media/azerite-essence/17" => wow.azerite_essences().media(17);
        "/data/wow/azerite-essence/index" => wow.azerite_essences().index();
        "/data/wow/azerite-essence/17" => wow.azerite_essences().get(17);
    }
    connected_realms(wow) {
        "/data/wow/connected-realm/index" => wow.connected_realms().index();
        "/data/wow/connected-realm/17" => wow.connected_realms().get(17);
    }
    covenants(wow) {
        "/data/wow/covenant/index" => wow.covenants().index();
        "/data/wow/covenant/17" => wow.covenants().get(17);
        "/data/wow/media/covenant/17" => wow.covenants().media(17);
        "/data/wow/covenant/soulbind/index" => wow.covenants().soulbind_index();
        "/data/wow/covenant/soulbind/17" => wow.covenants().soulbind(17);
        "/data/wow/covenant/conduit/index" => wow.covenants().conduit_index();
        "/data/wow/covenant/conduit/17" => wow.covenants().conduit(17);
    }
    creatures(wow) {
        "/data/wow/media/creature-display/17" => wow.creatures().display_media(17);
        "/data/wow/creature/17" => wow.creatures().get(17);
        "/data/wow/creature-family/index" => wow.creatures().family_index();
        "/data/wow/creature-family/17" => wow.creatures().family(17);
        "/data/wow/media/creature-family/17" => wow.creatures().family_media(17);
        "/data/wow/creature-type/index" => wow.creatures().type_index();
        "/data/wow/creature-type/17" => wow.creatures().creature_type(17);
    }
    decor(wow) {
        "/data/wow/decor/index" => wow.decor().index();
        "/data/wow/decor/17" => wow.decor().get(17);
    }
    fixture_hooks(wow) {
        "/data/wow/fixture-hook/index" => wow.fixture_hooks().index();
        "/data/wow/fixture-hook/17" => wow.fixture_hooks().get(17);
    }
    fixtures(wow) {
        "/data/wow/fixture/index" => wow.fixtures().index();
        "/data/wow/fixture/17" => wow.fixtures().get(17);
    }
    guild_crest(wow) {
        "/data/wow/media/guild-crest/border/17" => wow.guild_crest().border_media(17);
        "/data/wow/media/guild-crest/emblem/17" => wow.guild_crest().emblem_media(17);
        "/data/wow/guild-crest/index" => wow.guild_crest().components_index();
    }
    heirlooms(wow) {
        "/data/wow/heirloom/index" => wow.heirlooms().index();
        "/data/wow/heirloom/17" => wow.heirlooms().get(17);
    }
    item_appearances(wow) {
        "/data/wow/item-appearance/17" => wow.item_appearances().get(17);
        "/data/wow/item-appearance/set/index" => wow.item_appearances().set_index();
        "/data/wow/item-appearance/set/17" => wow.item_appearances().set(17);
        "/data/wow/item-appearance/slot/index" => wow.item_appearances().slot_index();
        "/data/wow/item-appearance/slot/HEAD" => wow.item_appearances().slot("HEAD");
    }
    items(wow) {
        "/data/wow/item/17" => wow.items().get(17);
        "/data/wow/item-class/index" => wow.items().class_index();
        "/data/wow/item-class/17" => wow.items().class(17);
        "/data/wow/item-set/index" => wow.items().set_index();
        "/data/wow/item-set/17" => wow.items().set(17);
        "/data/wow/item-class/17/item-subclass/29" => wow.items().subclass(17, 29);
        "/data/wow/media/item/17" => wow.items().media(17);
    }
    journal(wow) {
        "/data/wow/journal-expansion/index" => wow.journal().expansion_index();
        "/data/wow/journal-expansion/17" => wow.journal().expansion(17);
        "/data/wow/journal-encounter/index" => wow.journal().encounter_index();
        "/data/wow/journal-encounter/17" => wow.journal().encounter(17);
        "/data/wow/journal-instance/index" => wow.journal().instance_index();
        "/data/wow/journal-instance/17" => wow.journal().instance(17);
        "/data/wow/media/journal-instance/17" => wow.journal().instance_media(17);
    }
    modified_crafting(wow) {
        "/data/wow/modified-crafting/index" => wow.modified_crafting().index();
        "/data/wow/modified-crafting/category/index" => wow.modified_crafting().category_index();
        "/data/wow/modified-crafting/category/17" => wow.modified_crafting().category(17);
        "/data/wow/modified-crafting/reagent-slot-type/index" => wow.modified_crafting().reagent_slot_type_index();
        "/data/wow/modified-crafting/reagent-slot-type/17" => wow.modified_crafting().reagent_slot_type(17);
    }
    mounts(wow) {
        "/data/wow/mount/index" => wow.mounts().index();
        "/data/wow/mount/17" => wow.mounts().get(17);
    }
    mythic_keystone_affixes(wow) {
        "/data/wow/keystone-affix/index" => wow.mythic_keystone_affixes().index();
        "/data/wow/keystone-affix/17" => wow.mythic_keystone_affixes().get(17);
        "/data/wow/media/keystone-affix/17" => wow.mythic_keystone_affixes().media(17);
    }
    mythic_keystone_dungeons(wow) {
        "/data/wow/mythic-keystone/index" => wow.mythic_keystone_dungeons().mythic_keystone_index();
        "/data/wow/mythic-keystone/dungeon/index" => wow.mythic_keystone_dungeons().index();
        "/data/wow/mythic-keystone/dungeon/17" => wow.mythic_keystone_dungeons().get(17);
        "/data/wow/mythic-keystone/period/index" => wow.mythic_keystone_dungeons().mythic_keystone_period_index();
        "/data/wow/mythic-keystone/period/17" => wow.mythic_keystone_dungeons().mythic_keystone_period(17);
        "/data/wow/mythic-keystone/season/index" => wow.mythic_keystone_dungeons().mythic_keystone_season_index();
        "/data/wow/mythic-keystone/season/17" => wow.mythic_keystone_dungeons().mythic_keystone_season(17);
    }
    mythic_keystone_leaderboards(wow) {
        "/data/wow/connected-realm/17/mythic-leaderboard/index" => wow.mythic_keystone_leaderboards().index(17);
        "/data/wow/connected-realm/17/mythic-leaderboard/29/period/41" => wow.mythic_keystone_leaderboards().get(17, 29, 41);
    }
    mythic_raid_leaderboards(wow) {
        "/data/wow/leaderboard/hall-of-fame/sample-raid/alliance" => wow.mythic_raid_leaderboards().get("sample-raid", "alliance");
    }
    neighborhoods(wow) {
        "/data/wow/neighborhood-map/index" => wow.neighborhoods().map_index();
        "/data/wow/neighborhood-map/17" => wow.neighborhoods().map(17);
        "/data/wow/neighborhood-map/17/neighborhood/29" => wow.neighborhoods().get(17, 29);
    }
    pets(wow) {
        "/data/wow/pet/index" => wow.pets().index();
        "/data/wow/pet/17" => wow.pets().get(17);
        "/data/wow/media/pet/17" => wow.pets().media(17);
        "/data/wow/pet-ability/index" => wow.pets().ability_index();
        "/data/wow/pet-ability/17" => wow.pets().ability(17);
        "/data/wow/media/pet-ability/17" => wow.pets().ability_media(17);
    }
    playable_classes(wow) {
        "/data/wow/playable-class/index" => wow.playable_classes().index();
        "/data/wow/playable-class/17" => wow.playable_classes().get(17);
        "/data/wow/media/playable-class/17" => wow.playable_classes().media(17);
        "/data/wow/playable-class/17/pvp-talent-slots" => wow.playable_classes().pvp_talent_slots(17);
    }
    playable_races(wow) {
        "/data/wow/playable-race/index" => wow.playable_races().index();
        "/data/wow/playable-race/17" => wow.playable_races().get(17);
    }
    playable_specializations(wow) {
        "/data/wow/playable-specialization/index" => wow.playable_specializations().index();
        "/data/wow/playable-specialization/17" => wow.playable_specializations().get(17);
        "/data/wow/media/playable-specialization/17" => wow.playable_specializations().media(17);
    }
    power_types(wow) {
        "/data/wow/power-type/index" => wow.power_types().index();
        "/data/wow/power-type/17" => wow.power_types().get(17);
    }
    professions(wow) {
        "/data/wow/profession/index" => wow.professions().index();
        "/data/wow/profession/17" => wow.professions().get(17);
        "/data/wow/media/profession/17" => wow.professions().media(17);
        "/data/wow/profession/17/skill-tier/29" => wow.professions().skill_tier(17, 29);
        "/data/wow/recipe/17" => wow.professions().recipe(17);
        "/data/wow/media/recipe/17" => wow.professions().recipe_media(17);
    }
    pvp_seasons(wow) {
        "/data/wow/pvp-season/index" => wow.pvp_seasons().index();
        "/data/wow/pvp-season/17" => wow.pvp_seasons().get(17);
        "/data/wow/pvp-season/17/pvp-leaderboard/index" => wow.pvp_seasons().pvp_leaderboard_index(17);
        "/data/wow/pvp-season/17/pvp-leaderboard/3v3" => wow.pvp_seasons().pvp_leaderboard(17, "3v3");
        "/data/wow/pvp-season/17/pvp-reward/index" => wow.pvp_seasons().pvp_rewards_index(17);
    }
    pvp_tiers(wow) {
        "/data/wow/pvp-tier/index" => wow.pvp_tiers().index();
        "/data/wow/pvp-tier/17" => wow.pvp_tiers().get(17);
        "/data/wow/media/pvp-tier/17" => wow.pvp_tiers().media(17);
    }
    quests(wow) {
        "/data/wow/quest/index" => wow.quests().index();
        "/data/wow/quest/17" => wow.quests().get(17);
        "/data/wow/quest/category/index" => wow.quests().category_index();
        "/data/wow/quest/category/17" => wow.quests().category(17);
        "/data/wow/quest/area/index" => wow.quests().area_index();
        "/data/wow/quest/area/17" => wow.quests().area(17);
        "/data/wow/quest/type/index" => wow.quests().type_index();
        "/data/wow/quest/type/17" => wow.quests().quest_type(17);
    }
    realms(wow) {
        "/data/wow/realm/index" => wow.realms().index();
        "/data/wow/realm/sample-realm" => wow.realms().get("sample-realm");
    }
    regions(wow) {
        "/data/wow/region/index" => wow.regions().index();
        "/data/wow/region/17" => wow.regions().get(17);
    }
    reputations(wow) {
        "/data/wow/reputation-faction/index" => wow.reputations().faction_index();
        "/data/wow/reputation-faction/17" => wow.reputations().faction(17);
        "/data/wow/reputation-tiers/index" => wow.reputations().tiers_index();
        "/data/wow/reputation-tiers/17" => wow.reputations().tiers(17);
    }
    rooms(wow) {
        "/data/wow/room/index" => wow.rooms().index();
        "/data/wow/room/17" => wow.rooms().get(17);
    }
    searches(wow) {
        "/data/wow/search/azerite-essence" => wow.azerite_essences().search_with(&query());
        "/data/wow/search/connected-realm" => wow.connected_realms().search_with(&query());
        "/data/wow/search/creature" => wow.creatures().search_with(&query());
        "/data/wow/search/decor" => wow.decor().search_with(&query());
        "/data/wow/search/fixture" => wow.fixtures().search_with(&query());
        "/data/wow/search/fixture-hook" => wow.fixture_hooks().search_with(&query());
        "/data/wow/search/room" => wow.rooms().search_with(&query());
        "/data/wow/search/item" => wow.items().search_with(&query());
        "/data/wow/search/item-appearance" => wow.item_appearances().search_with(&query());
        "/data/wow/search/journal-encounter" => wow.journal().encounter_search_with(&query());
        "/data/wow/search/media" => wow.media().search_with(&query());
        "/data/wow/search/mount" => wow.mounts().search_with(&query());
        "/data/wow/search/realm" => wow.realms().search_with(&query());
        "/data/wow/search/spell" => wow.spells().search_with(&query());
    }
    spells(wow) {
        "/data/wow/spell/17" => wow.spells().get(17);
        "/data/wow/media/spell/17" => wow.spells().media(17);
    }
    talents(wow) {
        "/data/wow/talent-tree/index" => wow.talents().tree_index();
        "/data/wow/talent-tree/17/playable-specialization/29" => wow.talents().tree(17, 29);
        "/data/wow/talent-tree/17" => wow.talents().tree_nodes(17);
        "/data/wow/talent/index" => wow.talents().index();
        "/data/wow/talent/17" => wow.talents().get(17);
        "/data/wow/pvp-talent/index" => wow.talents().pvp_talent_index();
        "/data/wow/pvp-talent/17" => wow.talents().pvp_talent(17);
    }
    tech_talents(wow) {
        "/data/wow/tech-talent-tree/index" => wow.tech_talents().tree_index();
        "/data/wow/tech-talent-tree/17" => wow.tech_talents().tree(17);
        "/data/wow/tech-talent/index" => wow.tech_talents().index();
        "/data/wow/tech-talent/17" => wow.tech_talents().get(17);
        "/data/wow/media/tech-talent/17" => wow.tech_talents().media(17);
    }
    titles(wow) {
        "/data/wow/title/index" => wow.titles().index();
        "/data/wow/title/17" => wow.titles().get(17);
    }
    toys(wow) {
        "/data/wow/toy/index" => wow.toys().index();
        "/data/wow/toy/17" => wow.toys().get(17);
    }
    wow_token(wow) {
        "/data/wow/token/index" => wow.wow_token().index();
    }
}
