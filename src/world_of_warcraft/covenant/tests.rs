use crate::world_of_warcraft::test_utils::test_utils::{create_test_client, print_error};

#[tokio::test]
async fn test_covenant_functions() {
    let client = create_test_client().await;

    println!("\n=== Testing Covenant Functions ===");

    let covenant_index = client.covenants().index().await;
    print_error(&covenant_index, "get_covenants_index");

    let covenant_index = covenant_index.unwrap();
    let covenant = covenant_index.covenants.first().unwrap();
    let result = client.covenants().get(covenant.id).await;
    print_error(&result, "get_covenant");

    let result = client.covenants().media(covenant.id).await;
    print_error(&result, "get_covenant_media");

    let soulbind_index = client.covenants().soulbind_index().await;
    print_error(&soulbind_index, "get_soulbinds_index");

    let soulbind_index = soulbind_index.unwrap();
    let soulbind = soulbind_index.soulbinds.first().unwrap();
    let result = client.covenants().soulbind(soulbind.id).await;
    print_error(&result, "get_soulbind");

    let conduit_index = client.covenants().conduit_index().await;
    print_error(&conduit_index, "get_conduits_index");

    let conduit_index = conduit_index.unwrap();
    let conduit = conduit_index.conduits.first().unwrap();
    let result = client.covenants().conduit(conduit.id).await;
    print_error(&result, "get_conduit");
}
