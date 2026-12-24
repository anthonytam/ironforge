use super::super::support::{checked, client};
use super::Report;
use ironforge::{Locale, Region, SearchQuery};

#[tokio::test]
#[ignore = "requires application credentials"]
async fn retail_game_data() {
    let mut run = GameData {
        wow: client(Region::US, Locale::en_US),
        report: Report::default(),
    };
    // Bound the stack frame of each phase on the default libtest worker.
    Box::pin(run.catalogs()).await;
    Box::pin(run.encounters_and_pets()).await;
    Box::pin(run.classes_and_quests()).await;
    Box::pin(run.talent_indexes_and_collectibles()).await;
    Box::pin(run.related_resources()).await;
    Box::pin(run.standalone()).await;
    Box::pin(run.searches()).await;
    run.report.finish(159);
}

struct GameData {
    wow: ironforge::WorldOfWarcraftClient,
    report: Report,
}

macro_rules! read {
    ($run:ident, $resource:ident.$method:ident($($arg:expr),*)) => {
        // Keep each concrete request future off the test thread's stack.
        Box::pin(async {
            $run.report.read(
                concat!(stringify!($resource), ".", stringify!($method)),
                $run.wow.$resource().$method($($arg),*),
            ).await
        }).await
    };
}
// Prefer a known representative member with media when present, otherwise
// follow the first current ID. Never fan out across an entire index.
macro_rules! discover {
    ($run:ident, $resource:ident.$index:ident, $field:ident, $sample:expr, $($detail:ident),+) => {
        if let Some(index) = read!($run, $resource.$index()) {
            let entries = &index.$field;
            if let Some(entry) = entries.iter().find(|e| e.id == $sample).or_else(|| entries.first()) {
                $(read!($run, $resource.$detail(entry.id));)+
            }
        }
    };
}

impl GameData {
    async fn catalogs(&mut self) {
        discover!(self, achievements.index, achievements, 6, get, media);
        discover!(
            self,
            achievements.categories_index,
            categories,
            81,
            category
        );
        discover!(
            self,
            azerite_essences.index,
            azerite_essences,
            2,
            get,
            media
        );
        discover!(self, covenants.index, covenants, 1, get, media);
        discover!(self, covenants.conduit_index, conduits, 1, conduit);
        discover!(self, covenants.soulbind_index, soulbinds, 1, soulbind);
        discover!(
            self,
            creatures.family_index,
            creature_families,
            1,
            family,
            family_media
        );
        discover!(self, creatures.type_index, creature_types, 1, creature_type);
        discover!(self, decor.index, decor_items, 80, get);
        discover!(self, fixture_hooks.index, fixture_hooks, 2503, get);
        discover!(self, fixtures.index, fixtures, 141, get);
        discover!(self, heirlooms.index, heirlooms, 1, get);
        discover!(self, item_appearances.set_index, appearance_sets, 13, set);
        discover!(self, items.set_index, item_sets, 1, set);
    }
    async fn encounters_and_pets(&mut self) {
        discover!(self, journal.expansion_index, tiers, 68, expansion);
        discover!(self, journal.encounter_index, encounters, 89, encounter);
        discover!(
            self,
            journal.instance_index,
            instances,
            63,
            instance,
            instance_media
        );
        discover!(
            self,
            modified_crafting.category_index,
            categories,
            1,
            category
        );
        discover!(
            self,
            modified_crafting.reagent_slot_type_index,
            slot_types,
            16,
            reagent_slot_type
        );
        discover!(self, mounts.index, mounts, 6, get);
        discover!(self, mythic_keystone_affixes.index, affixes, 1, get, media);
        discover!(self, mythic_keystone_dungeons.index, dungeons, 197, get);
        discover!(self, neighborhoods.map_index, maps, 1, map);
        discover!(self, pets.index, pets, 39, get, media);
        discover!(
            self,
            pets.ability_index,
            abilities,
            110,
            ability,
            ability_media
        );
    }
    async fn classes_and_quests(&mut self) {
        discover!(
            self,
            playable_classes.index,
            character_classes,
            7,
            get,
            media,
            pvp_talent_slots
        );
        discover!(self, playable_races.index, races, 2, get);
        discover!(
            self,
            playable_specializations.index,
            character_specializations,
            262,
            get,
            media
        );
        discover!(self, power_types.index, power_types, 0, get);
        discover!(self, pvp_tiers.index, tiers, 1, get, media);
        discover!(self, quests.area_index, areas, 1, area);
        discover!(self, quests.category_index, categories, 1, category);
        discover!(self, quests.type_index, types, 1, quest_type);
        discover!(
            self,
            reputations.faction_index,
            reputation_factions,
            21,
            faction
        );
        discover!(self, reputations.tiers_index, reputation_tiers, 2, tiers);
        discover!(self, rooms.index, rooms, 1, get);
    }
    async fn talent_indexes_and_collectibles(&mut self) {
        discover!(self, talents.index, talents, 117163, get);
        discover!(self, talents.pvp_talent_index, pvp_talents, 40, pvp_talent);
        discover!(self, tech_talents.tree_index, talent_trees, 275, tree);
        discover!(self, tech_talents.index, talents, 863, get, media);
        discover!(self, titles.index, titles, 1, get);
        discover!(self, toys.index, toys, 30, get);
    }
    async fn related_resources(&mut self) {
        if let Some(index) = read!(self, items.class_index())
            && let Some(class) = index.item_classes.first()
            && let Some(detail) = read!(self, items.class(class.id))
            && let Some(subclass) = detail.item_subclasses.first()
        {
            read!(self, items.subclass(class.id, subclass.id));
        }
        if let Some(index) = read!(self, guild_crest.components_index()) {
            if let Some(border) = index.borders.first() {
                read!(self, guild_crest.border_media(border.id));
            }
            if let Some(emblem) = index.emblems.first() {
                read!(self, guild_crest.emblem_media(emblem.id));
            }
        }
        if let Some(index) = read!(self, professions.index())
            && let Some(entry) = index
                .professions
                .iter()
                .find(|entry| entry.id == 164)
                .or_else(|| index.professions.first())
        {
            read!(self, professions.media(entry.id));
            if let Some(detail) = read!(self, professions.get(entry.id))
                && let Some(tier) = detail.skill_tiers.first()
            {
                read!(self, professions.skill_tier(entry.id, tier.id));
            }
        }
        if let Some(index) = read!(self, realms.index())
            && let Some(first) = index.realms.first()
        {
            read!(self, realms.get(&first.slug));
        }
        if let Some(index) = read!(
            self,
            mythic_keystone_dungeons.mythic_keystone_period_index()
        ) {
            read!(
                self,
                mythic_keystone_dungeons.mythic_keystone_period(index.current_period.id)
            );
        }
        if let Some(index) = read!(
            self,
            mythic_keystone_dungeons.mythic_keystone_season_index()
        ) {
            read!(
                self,
                mythic_keystone_dungeons.mythic_keystone_season(index.current_season.id)
            );
        }
        if let Some(index) = read!(self, pvp_seasons.index()) {
            let season = index.current_season.id;
            read!(self, pvp_seasons.get(season));
            read!(self, pvp_seasons.pvp_leaderboard_index(season));
            read!(self, pvp_seasons.pvp_leaderboard(season, "3v3"));
            read!(self, pvp_seasons.pvp_rewards_index(season));
        }
    }
    async fn standalone(&mut self) {
        // Standalone documents, references without a numeric ID and historical
        // combinations (including a completed leaderboard period).
        read!(self, connected_realms.index());
        read!(self, connected_realms.get(11));
        read!(self, creatures.get(42722));
        read!(self, creatures.display_media(30221));
        read!(self, item_appearances.get(321));
        read!(self, item_appearances.slot_index());
        read!(self, item_appearances.slot("HEAD"));
        read!(self, items.get(19019));
        read!(self, items.media(19019));
        read!(self, modified_crafting.index());
        read!(self, mythic_keystone_dungeons.mythic_keystone_index());
        read!(self, mythic_keystone_leaderboards.index(11));
        read!(self, mythic_keystone_leaderboards.get(11, 197, 641));
        read!(self, mythic_raid_leaderboards.get("uldir", "alliance"));
        read!(self, neighborhoods.get(2, 17902));
        read!(self, professions.recipe(1631));
        read!(self, professions.recipe_media(1631));
        read!(self, quests.index());
        read!(self, quests.get(2));
        read!(self, regions.index());
        read!(self, regions.get(1));
        read!(self, spells.get(196607));
        read!(self, spells.media(196607));
        read!(self, talents.tree_index());
        read!(self, talents.tree(786, 262));
        read!(self, talents.tree_nodes(786));
        read!(self, wow_token.index());
    }
    async fn searches(&mut self) {
        let query = SearchQuery::new().page(1).page_size(3);
        macro_rules! search {
            ($resource:ident.$method:ident) => {
                if let Some(page) = read!(self, $resource.$method(&query)) {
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
    }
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
