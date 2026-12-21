use lightspeed_x::{LsResult, auth::Config, http::LightspeedClient};

#[tokio::main]
async fn main() -> LsResult<()> {
    let config = Config::from_env();
    let client = LightspeedClient::from_config(&config)
        .await
        .expect("no client :(");

    let results = client.sales().get_open_sales().await?;

    let handles: Vec<_> = results
        .into_iter()
        .map(|r| {
            let client = client.clone();
            tokio::spawn(async move {
                let sale = client.sales().get(r).await?;
                println!(
                    "Sale {}, customer {:?}",
                    sale.data.id, sale.data.customer_id
                );
                Ok::<(), lightspeed_x::LsError>(())
            })
        })
        .collect();

    for handle in handles {
        _ = handle.await.expect("goober");
    }

    Ok(())
}
