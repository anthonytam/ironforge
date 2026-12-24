use super::*;

contracts! { "retail_game_data.json", 61,
    auction_house(wow) {
        "/data/wow/connected-realm/17/auctions" => wow.auction_house().auctions(17);
        "/data/wow/auctions/commodities" => wow.auction_house().commodities();
    }
    azerite_essences(wow) {
        "/data/wow/media/azerite-essence/17" => wow.azerite_essences().media(17);
    }
    connected_realms(wow) {
        "/data/wow/connected-realm/index" => wow.connected_realms().index();
    }
    creatures(wow) {
        "/data/wow/media/creature-display/17" => wow.creatures().display_media(17);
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
    neighborhoods(wow) {
        "/data/wow/neighborhood-map/index" => wow.neighborhoods().map_index();
        "/data/wow/neighborhood-map/17" => wow.neighborhoods().map(17);
        "/data/wow/neighborhood-map/17/neighborhood/29" => wow.neighborhoods().get(17, 29);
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
    talents(wow) {
        "/data/wow/talent-tree/index" => wow.talents().tree_index();
        "/data/wow/talent-tree/17/playable-specialization/29" => wow.talents().tree(17, 29);
        "/data/wow/talent-tree/17" => wow.talents().tree_nodes(17);
    }
}
