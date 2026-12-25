use eyre::Result;

pub async fn run() -> Result<()> {
    _client::logout::logout().await
}
