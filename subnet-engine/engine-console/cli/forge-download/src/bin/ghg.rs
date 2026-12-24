use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    forge-download::cli::run().await
}
