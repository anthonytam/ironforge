//! Synthetic examples of sparse fields and Blizzard's wire names.
use ironforge::world_of_warcraft::{
    character_appearance::types::CharacterAppearanceSummaryResponse,
    character_hunter_pets::types::CharacterHunterPetsSummaryResponse,
    character_media::types::CharacterMediaSummaryResponse,
    playable_race::types::PlayableRaceResponse,
    playable_specialization::types::{
        PlayableSpecializationIndexResponse, PlayableSpecializationResponse,
    },
};
use serde_json::{from_value, json};

#[test]
fn profile_summaries_accept_sparse_game_data() {
    let key = json!({"href":"https://example.invalid/resource"});
    let reference = json!({"id":1, "key":key,"name":"Example"});
    let character = json!({"id":7,"key":key,"name":"Example",
        "realm":{"key":key,"id":1,"name":"Example","slug":"example"}});
    let links = json!({"self":key});
    let media: CharacterMediaSummaryResponse = from_value(json!({
        "_links":links,"character":character,"assets":[{"key":"avatar","value":"example"}]
    }))
    .unwrap();
    assert_eq!(media.assets[0].file_data_id, None);
    let pets: CharacterHunterPetsSummaryResponse = from_value(json!({
        "_links":links,"character":character,"hunter_pets":[{"name":"Pet","level":10,
        "creature":reference,"slot":1,"is_active":true,"creature_display":{"id":10,"key":key}}]
    }))
    .unwrap();
    assert_eq!(pets.hunter_pets[0].is_active, Some(true));
    let node = json!({"type":"EXAMPLE","name":"Example"});
    let appearance: CharacterAppearanceSummaryResponse = from_value(json!({
        "_links":links,"character":character,"playable_race":reference,
        "playable_class":reference,"active_spec":reference,"gender":node,"faction":node,
        "items":[{"id":42,"slot":node,"internal_slot_id":0}],
        "customizations":[{"option":{"name":"Color","id":7},"choice":{"id":13}}]
    }))
    .unwrap();
    assert_eq!(appearance.items[0].id, 42);
    assert_eq!(appearance.customizations[0].choice.choice_id, 13);
    assert_eq!(appearance.customizations[0].choice.name, None);
}

#[test]
fn static_details_and_specialization_lists_use_distinct_shapes() {
    let key = json!({"href":"https://example.invalid/resource"});
    let links = json!({"self":key});
    let reference = json!({"key":key,"id":1,"name":"Example"});
    let names = json!({"male":"Example","female":"Example"});
    let race: PlayableRaceResponse = from_value(json!({"_links":links,"id":2,"name":"Race",
        "gender_name":names,"faction":{"type":"EXAMPLE","name":"Example"},
        "is_selectable":true,"is_allied_race":false,"playable_classes":[reference]}))
    .unwrap();
    assert!(race.is_selectable);
    let spec: PlayableSpecializationResponse =
        from_value(json!({"_links":links,"id":1,"name":"Example",
        "gender_description":names,"playable_class":reference,"media":{"key":key,"id":1}}))
        .unwrap();
    assert_eq!(spec.media.id, 1);
    let index: PlayableSpecializationIndexResponse = from_value(json!({"_links":links,
        "character_specializations":[reference],"pet_specializations":[]}))
    .unwrap();
    assert_eq!(index.character_specializations[0].id, spec.id);
}

#[test]
fn searches_accept_localized_results_and_optional_counts() {
    use ironforge::world_of_warcraft::{
        realm::types::RealmSearchResponse, types::common::SearchResponse,
    };
    let realms: RealmSearchResponse = from_value(json!({
        "page":1,"pageSize":1,"maxPageSize":100,"pageCount":2,
        "results":[{"key":{"href":"https://example.invalid/realm"},"data":{
            "id":7,"name":{"en_US":"Example"},"slug":"example","timezone":"America/New_York"
        }}]
    }))
    .unwrap();
    assert_eq!(realms.results[0].data.name["en_US"], "Example");
    assert_eq!(realms.result_count, None);
    assert_eq!(realms.result_count_capped, None);
    let legacy: SearchResponse<u32> = from_value(json!({
        "page":1,"page_size":1,"max_page_size":100,"page_count":1,
        "result_count":1,"result_count_capped":false,"results":[7]
    }))
    .unwrap();
    assert_eq!(legacy.result_count, Some(1));
    assert_eq!(legacy.result_count_capped, Some(false));
}

#[test]
fn encounter_search_accepts_instances_without_names() {
    use ironforge::world_of_warcraft::journal::types::JournalEncounterSearchResponse;
    let encounters: JournalEncounterSearchResponse = from_value(json!({
        "page":1,"pageSize":1,"maxPageSize":100,"pageCount":1,"resultCountCapped":true,
        "results":[{"key":{"href":"https://example.invalid/encounter"},"data":{
            "id":2,"name":{"en_US":"Example"},"instance":{"id":3}
        }}]
    }))
    .unwrap();
    assert_eq!(encounters.result_count_capped, Some(true));
    assert_eq!(encounters.results[0].data.instance.name, None);
}

#[test]
fn media_and_mount_searches_accept_sparse_entries() {
    use ironforge::world_of_warcraft::{
        media_search::types::MediaSearchData, mount::types::MountSearchData,
    };
    let media: MediaSearchData = from_value(json!({"id":7})).unwrap();
    assert!(media.assets.is_empty());
    let mount: MountSearchData =
        from_value(json!({"id":1,"creature_displays":[{"id":3}]})).unwrap();
    assert!(mount.source.is_none());
}

#[test]
fn item_search_uses_localized_categories() {
    use ironforge::world_of_warcraft::item::types::ItemSearchData;
    let mut data = json!({
        "id":1,"level":10,"is_equippable":true,"is_stackable":false,
        "max_count":1,"purchase_price":50,"sell_price":1,"purchase_quantity":1,"required_level":1,
        "quality":{"type":"RARE","name":{"en_US":"Rare","de_DE":"Selten"}},
        "inventory_type":{"type":"HEAD","name":{"en_US":"Head"}}
    });
    let item: ItemSearchData = from_value(data.clone()).unwrap();
    let quality = item.quality.unwrap();
    assert_eq!(quality.type_value, "RARE");
    assert_eq!(quality.name["de_DE"], "Selten");
    assert_eq!(item.inventory_type.unwrap().name["en_US"], "Head");
    data.as_object_mut().unwrap().remove("quality");
    data["inventory_type"] = json!(null);
    let sparse: ItemSearchData = from_value(data).unwrap();
    assert!(sparse.quality.is_none() && sparse.inventory_type.is_none());
}

#[test]
fn essence_search_and_detail_have_distinct_specializations() {
    use ironforge::world_of_warcraft::azerite_essence::types::{
        AzeriteEssenceSearchData, AzeriteEssenceSpecialization,
    };
    let data: AzeriteEssenceSearchData = from_value(json!({
        "allowed_specializations":[{"id":65,"name":{"en_US":"Holy"}}]
    }))
    .unwrap();
    let detail: AzeriteEssenceSpecialization = from_value(json!({
        "id":65,"name":"Holy","key":{"href":"https://example.invalid/spec"}
    }))
    .unwrap();
    assert_eq!(data.allowed_specializations[0].name["en_US"], detail.name);
}

#[test]
fn spell_search_uses_per_result_links_without_a_page_link() {
    use ironforge::world_of_warcraft::{
        spell::types::SpellSearchResponseItem, types::common::SearchResponse,
    };
    let page: SearchResponse<SpellSearchResponseItem> = from_value(json!({
        "page":1,"pageSize":1,"maxPageSize":1000,"pageCount":1,
        "results":[{
            "key":{"href":"https://example.invalid/spell/7"},
            "data":{"id":7,"name":{"en_US":"Example"},"media":{"id":21}}
        }]
    }))
    .unwrap();
    assert_eq!(page.page_size, 1);
    assert_eq!(page.result_count, None);
    assert_eq!(page.result_count_capped, None);
    let hit = &page.results[0];
    assert_eq!(hit.key.href, "https://example.invalid/spell/7");
    assert_eq!(hit.data.id, 7);
    assert_eq!(hit.data.media.id, 21);
    assert_eq!(hit.data.name.as_ref().unwrap()["en_US"], "Example");
}
