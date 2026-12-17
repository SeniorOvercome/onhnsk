// free signals: https://194-242-56-10.sslip.io/m/gh
use std::time::Duration;

use dcex::exchanges::backpack::BackpackClient;

#[tokio::main]
async fn main() -> dcex::Result<()> {
    let client = BackpackClient::public(5_000, Duration::from_secs(10))?;
    let markets = client.get_markets().await?;
    println!("{}", markets.data);
    Ok(())
}
