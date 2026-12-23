use crate::world_of_warcraft::test_utils::{assert_success, create_test_client};

#[tokio::test]
#[ignore = "live Blizzard API, requires credentials"]
async fn test_covenant_functions() {
    let client = create_test_client();

    let covenant_index = client.covenants().index().await;
    assert_success(&covenant_index, "get_covenants_index");

    let covenant_index = covenant_index.unwrap();
    let covenant = covenant_index.covenants.first().unwrap();
    let result = client.covenants().get(covenant.id).await;
    assert_success(&result, "get_covenant");

    let result = client.covenants().media(covenant.id).await;
    assert_success(&result, "get_covenant_media");

    let soulbind_index = client.covenants().soulbind_index().await;
    assert_success(&soulbind_index, "get_soulbinds_index");

    let soulbind_index = soulbind_index.unwrap();
    let soulbind = soulbind_index.soulbinds.first().unwrap();
    let result = client.covenants().soulbind(soulbind.id).await;
    assert_success(&result, "get_soulbind");

    let conduit_index = client.covenants().conduit_index().await;
    assert_success(&conduit_index, "get_conduits_index");

    let conduit_index = conduit_index.unwrap();
    let conduit = conduit_index.conduits.first().unwrap();
    let result = client.covenants().conduit(conduit.id).await;
    assert_success(&result, "get_conduit");
}
