use super::Report;
use crate::{checked, support::client};
use ironforge::{Locale, Region, SearchQuery};

#[tokio::test]
#[ignore = "requires application credentials"]
async fn retail_game_data() {
    let wow = client(Region::US, Locale::en_US);
    let mut report = Report::default();
    macro_rules! read {
        ($resource:ident.$method:ident($($arg:expr),*)) => {
            // Keep each concrete request future off the test thread's stack.
            Box::pin(async {
                report.read(
                    concat!(stringify!($resource), ".", stringify!($method)),
                    wow.$resource().$method($($arg),*),
                ).await
            }).await
        };
    }
    // Prefer a known representative member with media when present, otherwise
    // follow the first current ID. Never fan out across an entire index.
    macro_rules! discover {
        ($resource:ident.$index:ident, $field:ident, $sample:expr, $($detail:ident),+) => {
            if let Some(index)=read!($resource.$index()) {
                let entries=&index.$field;
                if let Some(entry)=entries.iter().find(|e|e.id==$sample).or_else(||entries.first()){
                    $(read!($resource.$detail(entry.id));)+
                }
            }
        };
    }

    discover!(achievements.index, achievements, 6, get, media);
    discover!(achievements.categories_index, categories, 81, category);
    discover!(azerite_essences.index, azerite_essences, 2, get, media);
    discover!(covenants.index, covenants, 1, get, media);
    discover!(covenants.conduit_index, conduits, 1, conduit);
    discover!(covenants.soulbind_index, soulbinds, 1, soulbind);
    discover!(
        creatures.family_index,
        creature_families,
        1,
        family,
        family_media
    );
    discover!(creatures.type_index, creature_types, 1, creature_type);
    discover!(decor.index, decor_items, 80, get);
    discover!(fixture_hooks.index, fixture_hooks, 2503, get);
    discover!(fixtures.index, fixtures, 141, get);
    discover!(heirlooms.index, heirlooms, 1, get);
    discover!(item_appearances.set_index, appearance_sets, 13, set);
    discover!(items.set_index, item_sets, 1, set);
    discover!(journal.expansion_index, tiers, 68, expansion);
    discover!(journal.encounter_index, encounters, 89, encounter);
    discover!(
        journal.instance_index,
        instances,
        63,
        instance,
        instance_media
    );
    discover!(modified_crafting.category_index, categories, 1, category);
    discover!(
        modified_crafting.reagent_slot_type_index,
        slot_types,
        16,
        reagent_slot_type
    );
    discover!(mounts.index, mounts, 6, get);
    discover!(mythic_keystone_affixes.index, affixes, 1, get, media);
    discover!(mythic_keystone_dungeons.index, dungeons, 197, get);
    discover!(neighborhoods.map_index, maps, 1, map);
    discover!(pets.index, pets, 39, get, media);
    discover!(pets.ability_index, abilities, 110, ability, ability_media);
    discover!(
        playable_classes.index,
        character_classes,
        7,
        get,
        media,
        pvp_talent_slots
    );
    discover!(playable_races.index, races, 2, get);
    discover!(
        playable_specializations.index,
        character_specializations,
        262,
        get,
        media
    );
    discover!(power_types.index, power_types, 0, get);
    discover!(pvp_tiers.index, tiers, 1, get, media);
    discover!(quests.area_index, areas, 1, area);
    discover!(quests.category_index, categories, 1, category);
    discover!(quests.type_index, types, 1, quest_type);
    discover!(reputations.faction_index, reputation_factions, 21, faction);
    discover!(reputations.tiers_index, reputation_tiers, 2, tiers);
    discover!(rooms.index, rooms, 1, get);
    discover!(talents.index, talents, 117163, get);
    discover!(talents.pvp_talent_index, pvp_talents, 40, pvp_talent);
    discover!(tech_talents.tree_index, talent_trees, 275, tree);
    discover!(tech_talents.index, talents, 863, get, media);
    discover!(titles.index, titles, 1, get);
    discover!(toys.index, toys, 30, get);

    if let Some(index) = read!(items.class_index())
        && let Some(class) = index.item_classes.first()
        && let Some(detail) = read!(items.class(class.id))
        && let Some(subclass) = detail.item_subclasses.first()
    {
        read!(items.subclass(class.id, subclass.id));
    }
    if let Some(index) = read!(guild_crest.components_index()) {
        if let Some(border) = index.borders.first() {
            read!(guild_crest.border_media(border.id));
        }
        if let Some(emblem) = index.emblems.first() {
            read!(guild_crest.emblem_media(emblem.id));
        }
    }
    if let Some(index) = read!(professions.index())
        && let Some(entry) = index
            .professions
            .iter()
            .find(|entry| entry.id == 164)
            .or_else(|| index.professions.first())
    {
        read!(professions.media(entry.id));
        if let Some(detail) = read!(professions.get(entry.id))
            && let Some(tier) = detail.skill_tiers.first()
        {
            read!(professions.skill_tier(entry.id, tier.id));
        }
    }
    if let Some(index) = read!(realms.index())
        && let Some(first) = index.realms.first()
    {
        read!(realms.get(&first.slug));
    }
    if let Some(index) = read!(mythic_keystone_dungeons.mythic_keystone_period_index()) {
        read!(mythic_keystone_dungeons.mythic_keystone_period(index.current_period.id));
    }
    if let Some(index) = read!(mythic_keystone_dungeons.mythic_keystone_season_index()) {
        read!(mythic_keystone_dungeons.mythic_keystone_season(index.current_season.id));
    }
    if let Some(index) = read!(pvp_seasons.index()) {
        let season = index.current_season.id;
        read!(pvp_seasons.get(season));
        read!(pvp_seasons.pvp_leaderboard_index(season));
        read!(pvp_seasons.pvp_leaderboard(season, "3v3"));
        read!(pvp_seasons.pvp_rewards_index(season));
    }

    // Standalone documents, references without a numeric ID and historical
    // combinations (including a completed leaderboard period).
    read!(connected_realms.index());
    read!(connected_realms.get(11));
    read!(creatures.get(42722));
    read!(creatures.display_media(30221));
    read!(item_appearances.get(321));
    read!(item_appearances.slot_index());
    read!(item_appearances.slot("HEAD"));
    read!(items.get(19019));
    read!(items.media(19019));
    read!(modified_crafting.index());
    read!(mythic_keystone_dungeons.mythic_keystone_index());
    read!(mythic_keystone_leaderboards.index(11));
    read!(mythic_keystone_leaderboards.get(11, 197, 641));
    read!(mythic_raid_leaderboards.get("uldir", "alliance"));
    read!(neighborhoods.get(2, 17902));
    read!(professions.recipe(1631));
    read!(professions.recipe_media(1631));
    read!(quests.index());
    read!(quests.get(2));
    read!(regions.index());
    read!(regions.get(1));
    read!(spells.get(196607));
    read!(spells.media(196607));
    read!(talents.tree_index());
    read!(talents.tree(786, 262));
    read!(talents.tree_nodes(786));
    read!(wow_token.index());

    let query = SearchQuery::new().page(1).page_size(3);
    macro_rules! search {
        ($resource:ident.$method:ident) => {
            if let Some(page) = read!($resource.$method(&query)) {
                assert_eq!(page.page, 1);
                assert!(page.results.len() <= 3);
            }
        };
    }
    search!(azerite_essences.search_with);
    search!(connected_realms.search_with);
    search!(creatures.search_with);
    search!(decor.search_with);
    search!(fixtures.search_with);
    search!(fixture_hooks.search_with);
    search!(rooms.search_with);
    search!(items.search_with);
    search!(item_appearances.search_with);
    search!(journal.encounter_search_with);
    search!(media.search_with);
    search!(mounts.search_with);
    search!(realms.search_with);
    search!(spells.search_with);

    report.finish(159);
}

#[tokio::test]
#[ignore = "requires application credentials"]
async fn localized_eu() {
    let wow = client(Region::EU, Locale::fr_FR);
    let realms = checked("EU realms", wow.realms().index()).await;
    let first = realms.realms.first().expect("EU realm index empty");
    let realm = checked("EU realm", wow.realms().get(&first.slug)).await;
    assert_eq!(first.id, realm.id);
    let page = checked(
        "French item search",
        wow.items()
            .search_with(&SearchQuery::new().field("id", 19019).page_size(1)),
    )
    .await;
    let hit = page.results.first().expect("missing localized item");
    assert_eq!(hit.data.id, 19019);
    assert!(
        hit.data
            .name
            .as_ref()
            .is_some_and(|names| names.contains_key("fr_FR"))
    );
}
