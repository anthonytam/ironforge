use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_covenant_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Covenant Functions ===");

    let covenant_index = client.get_covenant_index().await;
    print_error(&covenant_index, "get_covenants_index");

    let covenant_index = covenant_index.unwrap();
    let covenant = covenant_index.covenants.first().unwrap();
    let result = client.get_covenant(covenant.id).await;
    print_error(&result, "get_covenant");

    let result = client.get_covenant_media(covenant.id).await;
    print_error(&result, "get_covenant_media");

    let soulbind_index = client.get_soulbind_index().await;
    print_error(&soulbind_index, "get_soulbinds_index");

    let soulbind_index = soulbind_index.unwrap();
    let soulbind = soulbind_index.soulbinds.first().unwrap();
    let result = client.get_soulbind(soulbind.id).await;
    print_error(&result, "get_soulbind");

    let conduit_index = client.get_conduit_index().await;
    print_error(&conduit_index, "get_conduits_index");

    let conduit_index = conduit_index.unwrap();
    let conduit = conduit_index.conduits.first().unwrap();
    let result = client.get_conduit(conduit.id).await;
    print_error(&result, "get_conduit");
}
