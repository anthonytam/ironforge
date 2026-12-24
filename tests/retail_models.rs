//! Synthetic retail Game Data responses. Keep credentialed examples out of fixtures.
use ironforge::world_of_warcraft::{
    pet::types::{PetAbilityResponse, PetResponse},
    playable_class::types::{PlayableClassIndexResponse, PlayableClassResponse},
    profession::types::{ProfessionResponse, RecipeResponse},
    spell::types::SpellResponse,
    types::common::MediaReference,
};
use serde_json::{Value, from_value, json};

fn link() -> Value {
    json!({"href":"https://example.invalid/resource"})
}

fn reference() -> Value {
    json!({"key":link(),"id":7,"name":"Example"})
}

#[test]
fn detail_media_has_a_key_and_id_while_direct_links_stay_flat() {
    let media = json!({"key":link(),"id":9});
    let links = json!({"self":link()});
    let kind = json!({"type":"EXAMPLE","name":"Example"});
    let spell: SpellResponse = from_value(json!({
        "_links":links,"id":1,"name":"Example","description":"Example","media":media
    }))
    .unwrap();
    let pet: PetResponse = from_value(json!({
        "_links":links,"id":2,"name":"Example","description":"Example","media":media,
        "battle_pet_type":kind,"is_capturable":true,"is_tradable":false,"is_battlepet":true,
        "is_alliance_only":false,"is_horde_only":false,"abilities":[],"source":kind,
        "icon":"example","is_random_creature_display":false
    }))
    .unwrap();
    let ability: PetAbilityResponse = from_value(json!({
        "_links":links,"id":3,"name":"Example","media":media,"battle_pet_type":kind,"rounds":1
    }))
    .unwrap();
    let index: PlayableClassIndexResponse =
        from_value(json!({"_links":links,"classes":[reference()]})).unwrap();
    let class: PlayableClassResponse = from_value(json!({
        "_links":links,"id":7,"name":"Example","gender_name":{"male":"A","female":"B"},
        "power_type":reference(),"specializations":[],"media":media,"pvp_talent_slots":link(),
        "playable_races":[]
    }))
    .unwrap();
    assert_eq!(index.character_classes[0].id, class.id);
    assert_eq!(class.pvp_talent_slots.href, link()["href"]);
    let profession: ProfessionResponse = from_value(json!({
        "_links":links,"id":4,"name":"Example","description":"Example","media":media
    }))
    .unwrap();
    assert!(profession.skill_tiers.is_empty() && profession.icon.is_none());
    let recipe: RecipeResponse = from_value(json!({
        "_links":links,"id":5,"name":"Example","media":media,"reagents":[]
    }))
    .unwrap();
    assert!(recipe.description.is_none());
    for asset in [
        spell.media,
        pet.media,
        ability.media,
        class.media,
        profession.media,
        recipe.media,
    ] {
        assert_eq!(asset.id, 9);
        assert_eq!(asset.key.href, link()["href"]);
    }
    assert!(from_value::<MediaReference>(json!({"key":link()})).is_err());
}

#[test]
fn sparse_media_and_creature_type_references() {
    use ironforge::world_of_warcraft::{
        covenant::types::CovenantMediaResponse, creature::types::Creature,
        journal::types::JournalInstanceMediaResponse,
    };
    let mut data = json!({"_links":{"self":link()},"assets":[{"key":"icon","value":"example"}]});
    let journal: JournalInstanceMediaResponse = from_value(data.clone()).unwrap();
    assert!(journal.id.is_none() && journal.assets[0].file_data_id.is_none());
    data["assets"][0]["file_data_id"] = json!(42);
    let covenant: CovenantMediaResponse = from_value(data).unwrap();
    assert_eq!(covenant.assets[0].file_data_id, 42);
    assert!(covenant.id.is_none());
    let creature: Creature = from_value(json!({
        "_links":{"self":link()},"id":1,"name":"Example","type":reference(),
        "family":reference(),"creature_displays":[{"key":link(),"id":3}],"is_tameable":false
    }))
    .unwrap();
    assert_eq!(creature.creature_type.key.href, link()["href"]);
    assert_eq!(creature.creature_displays[0].id, 3);
}

#[test]
fn covenant_abilities_and_conduits_embed_spell_tooltips() {
    use ironforge::world_of_warcraft::covenant::types::{
        ConduitResponse, CovenantResponse, SoulbindResponse,
    };
    let links = json!({"self":link()});
    let tooltip = json!({"spell":reference(),"description":"Example","cast_time":"Instant"});
    let covenant: CovenantResponse = from_value(json!({
        "_links":links,"id":1,"name":"Example","description":"Example","renown_rewards":[],
        "signature_ability":{"id":4,"spell_tooltip":tooltip},
        "class_abilities":[{"id":5,"playable_class":reference(),"spell_tooltip":tooltip}]
    }))
    .unwrap();
    assert_eq!(
        covenant.signature_ability.unwrap().spell_tooltip.spell.id,
        7
    );
    assert_eq!(covenant.class_abilities[0].id, 5);
    let conduit: ConduitResponse = from_value(json!({
        "_links":links,"id":2,"name":"Example","item":reference(),
        "socket_type":{"type":"EXAMPLE","name":"Example"},
        "ranks":[{"id":8,"tier":0,"spell_tooltip":tooltip}]
    }))
    .unwrap();
    assert_eq!((conduit.ranks[0].id, conduit.ranks[0].tier), (8, 0));
    let soulbind: SoulbindResponse = from_value(json!({
        "_links":links,"id":3,"name":"Example","covenant":reference(),"creature":reference(),
        "follower":{"name":"Example","id":1},"talent_tree":reference()
    }))
    .unwrap();
    assert_eq!(soulbind.talent_tree.id, 7);
}

#[test]
fn journal_sections_can_group_children_without_body_text() {
    use ironforge::world_of_warcraft::{
        journal::types::JournalEncounterResponse,
        modified_crafting::types::ModifiedCraftingCategoryIndex,
    };
    let encounter:JournalEncounterResponse=from_value(json!({
        "_links":{"self":link()},"id":2,"name":"Example","creatures":[],
        "items":[{"id":9,"item":reference()}],"instance":reference(),"category":{"type":"DUNGEON"},
        "sections":[{"id":3,"title":"Heading","sections":[{"id":4,"title":"Child","spell":reference()}]}]
    })).unwrap();
    assert_eq!(encounter.category.category_type, "DUNGEON");
    assert_eq!(encounter.items[0].id, 9);
    assert_eq!(encounter.items[0].quantity, None);
    assert!(encounter.sections[0].body_text.is_none());
    let child = &encounter.sections[0].sections.as_ref().unwrap()[0];
    assert_eq!(child.spell.as_ref().unwrap().id, 7);
    let index: ModifiedCraftingCategoryIndex = from_value(json!({
        "_links":{"self":link()},"categories":[{"key":link(),"id":1}]
    }))
    .unwrap();
    assert_eq!(index.categories[0].name, None);
}

#[test]
fn reputation_tiers_preserve_negative_thresholds_and_parent_links() {
    use ironforge::world_of_warcraft::reputations::types::{
        ReputationFaction, ReputationFactionIndex, ReputationTiers,
    };
    let links = json!({"self":link()});
    let index: ReputationFactionIndex = from_value(json!({
        "_links":links,"factions":[reference()],"root_factions":[reference()]
    }))
    .unwrap();
    let faction: ReputationFaction = from_value(json!({
        "_links":links,"id":7,"name":"Example","reputation_tiers":{"key":link(),"id":2}
    }))
    .unwrap();
    assert_eq!(index.reputation_factions[0].id, faction.id);
    let tiers: ReputationTiers = from_value(json!({
        "_links":links,"id":2,"faction":reference(),
        "tiers":[{"id":1,"name":"Example","min_value":-42000,"max_value":-6001}]
    }))
    .unwrap();
    assert_eq!(tiers.id, faction.reputation_tiers.unwrap().id);
    assert_eq!(tiers.tiers[0].min_value, -42000);
}

#[test]
fn tech_trees_can_be_classless_and_affix_names_can_be_null() {
    use ironforge::world_of_warcraft::{
        mythic_keystone_affix::types::{MythicKeystoneAffix, MythicKeystoneAffixIndex},
        tech_talent::types::{TechTalentResponse, TechTalentTreeResponse},
    };
    let links = json!({"self":link()});
    let media = json!({"key":link(),"id":8});
    let tree: TechTalentTreeResponse =
        from_value(json!({"id":7,"max_tiers":2,"talents":[reference()]})).unwrap();
    assert!(tree.playable_class.is_none());
    let talent:TechTalentResponse=from_value(json!({
        "_links":links,"id":2,"tier":0,"display_order":1,"name":"Example","media":media,"talent_tree":reference()
    })).unwrap();
    assert_eq!(talent.talent_tree.id, tree.id);
    let index: MythicKeystoneAffixIndex = from_value(json!({
        "_links":links,"affixes":[{"key":link(),"id":7,"name":null}]
    }))
    .unwrap();
    let affix: MythicKeystoneAffix = from_value(json!({
        "_links":links,"id":7,"name":null,"description":null,"media":media
    }))
    .unwrap();
    assert_eq!(index.affixes[0].id, affix.id);
    assert!(affix.name.is_none() && affix.icon.is_none());
}

#[test]
fn mythic_leaderboards_distinguish_runs_from_hall_of_fame_entries() {
    use ironforge::world_of_warcraft::{
        mythic_keystone_leaderboard::types::MythicKeystoneLeaderboard,
        mythic_raid_leaderboard::types::MythicRaidLeaderboard,
    };
    let faction = json!({"type":"ALLIANCE"});
    let realm = json!({"key":link(),"id":1,"slug":"example"});
    let member = json!({"profile":{"name":"Example","id":2,"realm":realm},
        "faction":faction,"specialization":{"key":link(),"id":3}});
    let runs: MythicKeystoneLeaderboard = from_value(json!({
        "_links":{"self":link()},"map":{"name":"Example","id":7},"period":1,
        "period_start_timestamp":1,"period_end_timestamp":2,"connected_realm":link(),
        "leading_groups":[{"ranking":1,"duration":10,"completed_timestamp":2,
            "keystone_level":5,"members":[member]}],
        "keystone_affixes":[{"keystone_affix":reference(),"starting_level":2}],
        "map_challenge_mode_id":1,"name":"Example"
    }))
    .unwrap();
    assert_eq!(runs.keystone_affixes[0].starting_level, 2);
    assert_eq!(runs.leading_groups[0].members[0].specialization.id, 3);
    let hall:MythicRaidLeaderboard=from_value(json!({
        "_links":{"self":link()},"slug":"example","criteria_type":"EXAMPLE",
        "entries":[{"guild":{"id":1,"name":"Example","realm":{"id":3,"slug":"example","name":"Example"}},
            "faction":faction,"timestamp":123,"rank":1,"region":"US"}],
        "journal_instance":reference()
    })).unwrap();
    assert_eq!(hall.entries[0].guild.realm.slug, "example");
    assert_eq!(hall.entries[0].rank, 1);
}

#[test]
fn pvp_characters_rewards_and_tier_links_use_distinct_shapes() {
    use ironforge::world_of_warcraft::{
        pvp_season::types::{Character, Reward},
        pvp_tier::types::PvpTierResponse,
    };
    let bracket = json!({"id":1,"type":"EXAMPLE"});
    let character: Character = from_value(json!({
        "name":"Example","id":1,"realm":{"key":link(),"id":3,"slug":"example"}
    }))
    .unwrap();
    assert!(character.key.is_none());
    let reward: Reward = from_value(json!({"bracket":bracket,"achievement":reference(),
        "rating_cutoff":100,"faction":{"type":"ALLIANCE","name":"Alliance"}}))
    .unwrap();
    assert_eq!(reward.faction.unwrap().faction_type, "ALLIANCE");
    let tier:PvpTierResponse=from_value(json!({"_links":{"self":link()},"name":"Example","id":1,
        "bracket":bracket,"media":{"key":link(),"id":2},"max_rating":100,"min_rating":0,"rating_type":1})).unwrap();
    assert_eq!(tier.links.self_link.href, link()["href"]);
}

#[test]
fn pvp_leaderboard_index_allows_entries_without_ids() {
    use ironforge::world_of_warcraft::pvp_season::types::PvpLeaderboardIndexResponse;
    let index: PvpLeaderboardIndexResponse = from_value(json!({
        "season":{"key":link(),"id":7},
        "leaderboards":[
            {"key":link(),"name":"First","id":2},
            {"key":link(),"name":"Second"}
        ]
    }))
    .unwrap();
    assert_eq!(index.leaderboards[0].id, Some(2));
    assert_eq!(index.leaderboards[1].id, None);
    assert!(!index.leaderboards[1].key.href.is_empty());
}

#[test]
fn category_hierarchy_keeps_faction_totals_and_optional_children() {
    use ironforge::world_of_warcraft::achievements::types::{
        AchievementCategoryIndex, AchievementSummaryCategory,
    };
    let links = json!({"self":link()});
    let index: AchievementCategoryIndex = from_value(json!({
        "_links":links, "categories":[], "root_categories":[reference()], "guild_categories":[reference()]
    })).unwrap();
    let category: AchievementSummaryCategory = from_value(json!({
        "_links":links, "achievements":[], "id":7, "name":"Example", "is_guild_category":false,
        "aggregates_by_faction":{"alliance":{"points":500,"quantity":8}},
        "subcategories":[reference()], "display_order":3
    }))
    .unwrap();
    assert_eq!(category.id, Some(index.root_categories[0].id));
    assert_eq!(category.subcategories[0].id, index.guild_categories[0].id);
    let totals = category.aggregates_by_faction.unwrap();
    assert_eq!(totals.alliance.unwrap().quantity, 8);
    assert!(totals.horde.is_none());
}

#[test]
fn specialization_keeps_role_tree_links_and_partial_pvp_tooltips() {
    use ironforge::world_of_warcraft::playable_specialization::types::PlayableSpecializationResponse;
    let spec: PlayableSpecializationResponse = from_value(json!({
        "_links":{"self":link()}, "id":1, "name":"Example", "playable_class":reference(),
        "gender_description":{"male":"A","female":"B"}, "media":{"key":link(),"id":4},
        "role":{"name":"Example","type":"HEALER"}, "power_type":reference(),
        "spec_talent_tree":{"key":link(),"name":"Example"}, "hero_talent_trees":[reference()],
        "pvp_talents":[{"talent":reference(),"spell_tooltip":{"cast_time":"Instant","power_cost":null}}]
    })).unwrap();
    assert_eq!(spec.role.unwrap().type_value, "HEALER");
    assert_eq!(spec.spec_talent_tree.unwrap().id, None);
    assert_eq!(spec.hero_talent_trees[0].id, 7);
    assert_eq!(
        spec.pvp_talents[0]
            .spell_tooltip
            .as_ref()
            .unwrap()
            .power_cost,
        None
    );
}

#[test]
fn auction_and_catalog_links_survive_sparse_responses() {
    use ironforge::world_of_warcraft::{
        auction_house::types::Auctions, power_type::types::PowerTypeIndexResponse,
    };
    let snapshot: Auctions = from_value(json!({
        "_links":{"self":link()}, "commodities":link(), "auctions":[]
    }))
    .unwrap();
    assert_eq!(snapshot.commodities.unwrap().href, link()["href"]);
    let sparse: PowerTypeIndexResponse = from_value(json!({"power_types":[]})).unwrap();
    assert!(sparse.links.is_none());
    let index: PowerTypeIndexResponse =
        from_value(json!({"_links":{"self":link()},"power_types":[]})).unwrap();
    assert_eq!(index.links.unwrap().self_link.href, link()["href"]);
}

#[test]
fn auction_duration_labels_round_trip_and_new_labels_keep_the_snapshot_usable() {
    use ironforge::world_of_warcraft::auction_house::types::{AuctionTimeLeft, Auctions};
    for (label, expected) in [
        ("SHORT", AuctionTimeLeft::SHORT),
        ("MEDIUM", AuctionTimeLeft::MEDIUM),
        ("LONG", AuctionTimeLeft::LONG),
        ("VERY_LONG", AuctionTimeLeft::VERY_LONG),
    ] {
        assert_eq!(
            from_value::<AuctionTimeLeft>(json!(label)).unwrap(),
            expected
        );
        assert_eq!(serde_json::to_value(expected).unwrap(), label);
    }

    let mut data: Value = serde_json::from_str(include_str!("fixtures/auctions.json")).unwrap();
    let mut other = data["auctions"][0].clone();
    other["time_left"] = json!("FUTURE_DURATION");
    data["auctions"].as_array_mut().unwrap().push(other);
    let snapshot: Auctions = from_value(data).unwrap();
    assert_eq!(snapshot.auctions[0].time_left, AuctionTimeLeft::VERY_LONG);
    assert_eq!(snapshot.auctions[1].time_left, AuctionTimeLeft::UNKNOWN);
    assert_eq!(
        serde_json::to_value(AuctionTimeLeft::UNKNOWN).unwrap(),
        "UNKNOWN"
    );
    assert!(from_value::<AuctionTimeLeft>(Value::Null).is_err());
}
