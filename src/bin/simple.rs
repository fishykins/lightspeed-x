use lightspeed_x::{LsResult, api::SalesQuery, auth::Config, http::LightspeedClient};

#[tokio::main]
async fn main() -> LsResult<()> {
    let config = Config::from_env();
    let client = LightspeedClient::from_config(&config)
        .await
        .expect("no client :(");

    let query = SalesQuery {
        invoice_number: Some("1813".to_string()),
        ..Default::default()
    };

    let results = client.sales().search_all(query).await?;

    for r in results {
        println!("Sale {} - Customer {:?}", r.id, r.customer_id);
    }

    println!("======================");

    let open_fulfillments = client.fulfillments().get_open().await?;

    for f in open_fulfillments {
        println!("{:?}", f);
        println!("--------------------");
    }

    /*
        let handles: Vec<_> = results
            .into_iter()
            .map(|r| {
                let client = client.clone();
                tokio::spawn(async move {
                    let sale = client.sales().get(r).await?;
                    println!("Sale {}, customer {:?}", sale.id, sale.customer_id);
                    Ok::<(), lightspeed_x::LsError>(())
                })
            })
            .collect();

        for handle in handles {
            _ = handle.await.expect("goober");
        }
    */

    Ok(())
}
