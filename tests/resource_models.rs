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
        "customizations":[{"option":{"name":"Color","id":7},"choice":{"name":"Blue","id":13}}]
    }))
    .unwrap();
    assert_eq!(appearance.items[0].id, 42);
    assert_eq!(appearance.customizations[0].choice.choice_id, 13);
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
        "gender_description":names,"playable_class":reference,"media":key}))
        .unwrap();
    let index: PlayableSpecializationIndexResponse = from_value(json!({"_links":links,
        "character_specializations":[reference],"pet_specializations":[]}))
    .unwrap();
    assert_eq!(index.character_specializations[0].id, spec.id);
}

#[test]
fn search_fields_decode_localized_categories_and_large_prices() {
    use ironforge::world_of_warcraft::{
        azerite_essence::types::AzeriteEssenceSearchData,
        item::types::{ItemSearchData, ItemSearchLabel},
    };
    let item:ItemSearchData=from_value(json!({"id":1,"level":10,"is_equippable":true,"is_stackable":false,
        "max_count":1,"purchase_price":5000000000u64,"sell_price":1,"purchase_quantity":1,"required_level":1,
        "quality":{"type":"RARE","name":{"en_US":"Rare"}},"inventory_type":"HEAD"
    })).unwrap();
    assert!(matches!(
        item.quality,
        Some(ItemSearchLabel::Category { .. })
    ));
    assert!(matches!(
        item.inventory_type,
        Some(ItemSearchLabel::Text(_))
    ));
    assert_eq!(item.purchase_price, 5000000000);
    let essence: AzeriteEssenceSearchData = from_value(json!({
        "allowed_specializations":[{"id":65,"name":{"en_US":"Holy"}}]
    }))
    .unwrap();
    assert_eq!(essence.allowed_specializations[0].id, 65);
}
