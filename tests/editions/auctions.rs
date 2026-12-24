//! Manual probes with at most four requests per Classic family and five for Forever.
//! Label each request for the same field audit used by the retail suite.
use super::support::{ENDPOINT, application, send};
use ironforge::{Locale, Region};

async fn read<T>(
    label: &'static str,
    call: impl Future<Output = ironforge::Result<T>>,
) -> ironforge::Result<T> {
    ENDPOINT.scope(label, send(call)).await
}

#[cfg(feature = "wow-classic")]
async fn classic_market<T>(
    label: &'static str,
    call: impl Future<Output = ironforge::Result<T>>,
) -> ironforge::Result<Option<T>> {
    match read(label, call).await {
        Ok(value) => Ok(Some(value)),
        Err(ironforge::Error::EndpointNotFoundError(_)) => {
            eprintln!("{label} unavailable (HTTP 404), response shape unverified");
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

#[cfg(feature = "wow-classic")]
#[tokio::test]
#[ignore = "requires application credentials and may download large Classic auctions"]
async fn classic_auctions() -> ironforge::Result<()> {
    let client = application(Region::US, Locale::en_US);
    for (wow, labels) in [
        (
            client.world_of_warcraft_classic(),
            [
                "classic.realm_index",
                "classic.realm",
                "classic.house_index",
                "classic.auctions",
            ],
        ),
        (
            client.world_of_warcraft_classic_era(),
            [
                "era.realm_index",
                "era.realm",
                "era.house_index",
                "era.auctions",
            ],
        ),
    ] {
        let realms = wow.connected_realms();
        let index = read(labels[0], realms.index()).await?;
        let first = index.connected_realms.first().expect("no connected realms");
        let id = url::Url::parse(&first.href)
            .ok()
            .and_then(|url| {
                url.path()
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()?
                    .parse::<u32>()
                    .ok()
            })
            .expect("missing connected realm ID");
        let realm = read(labels[1], realms.get(id)).await?;
        assert_eq!(realm.id, id);
        let api = wow.auction_house();
        let Some(index) = classic_market(labels[2], api.index(id)).await? else {
            continue;
        };
        let house = index.auctions.first().expect("empty auction house index");
        if let Some(snapshot) = classic_market(labels[3], api.auctions(id, house.id)).await? {
            assert_eq!(snapshot.id, house.id);
            assert!(
                snapshot
                    .auctions
                    .iter()
                    .all(|a| a.item.id > 0 && a.quantity > 0)
            );
        }
    }
    Ok(())
}

#[cfg(feature = "wow-forever")]
#[tokio::test]
#[ignore = "requires application credentials and downloads large Forever auctions"]
async fn forever_auctions() -> ironforge::Result<()> {
    let wow = application(Region::US, Locale::en_US).world_of_warcraft_forever();
    let rulesets = wow.rulesets();
    let index = read("forever.rulesets", rulesets.index()).await?;
    let id = index.rulesets.first().expect("empty ruleset index").id;
    let ruleset = read("forever.ruleset", rulesets.get(id)).await?;
    assert_eq!(ruleset.id, id);
    let api = wow.auction_house();
    let houses = read("forever.house_index", api.index(id)).await?;
    let house = houses
        .auctions
        .first()
        .expect("empty auction house index")
        .id;
    {
        let snapshot = read("forever.auctions", api.auctions(id, house)).await?;
        assert_eq!(snapshot.id, house);
        assert!(
            snapshot
                .auctions
                .iter()
                .all(|a| a.item.id > 0 && a.quantity > 0)
        );
    }
    let commodities = read("forever.commodities", api.commodities(id, house)).await?;
    assert!(
        commodities
            .auctions
            .iter()
            .all(|a| a.item.id > 0 && a.quantity > 0 && a.unit_price.is_some())
    );
    Ok(())
}
