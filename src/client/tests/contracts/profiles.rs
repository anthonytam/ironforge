use super::*;

contracts! { "retail_profiles.json", 12,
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
    character_collections(wow) {
        "/profile/wow/character/sample-realm/hero/collections/decor" => wow.character_collections().decor_collection_summary("sample-realm", "hero");
        "/profile/wow/character/sample-realm/hero/collections/transmogs" => wow.character_collections().transmog_collection_summary("sample-realm", "hero");
    }
    character_houses(wow) {
        "/profile/wow/character/sample-realm/hero/house/house-1" => wow.character_houses().summary("sample-realm", "hero", 1);
    }
}
