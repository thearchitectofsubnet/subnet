use eyre::Result;

pub async fn run() -> Result<()> {
    let dir = _common::utils::data_dir();
    std::fs::create_dir_all(&dir)?;
    let db = dir.join("server.db");
    if !db.exists() {
        std::fs::File::create(&db)?;
    }
    let settings = _server::Settings::embedded(format!(
        "sqlite://{}",
        db.display()
    ));
    let addr: std::net::SocketAddr = "127.0.0.1:8888".parse()?;
    _server::launch::<_server_sqlite::Sqlite>(settings, addr).await
}
