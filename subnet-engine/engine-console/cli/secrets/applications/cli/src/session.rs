use crate::{client::SecretsClient, config::SecretsConfig, crypto::CryptoContext, error::CliError};
use tracing::debug;

/// A loaded project session: config + crypto context + authenticated HTTP client.
pub struct Session {
    crypto: CryptoContext,
    client: SecretsClient,
}

impl Session {
    /// Load config from `.secretsrc`, derive encryption key and auth token.
    pub fn load() -> Result<Self, CliError> {
        debug!("Loading config");
        let config = SecretsConfig::load()?;
        debug!("Config loaded, server: {}", config.url);

        let crypto = CryptoContext::new(&config.passphrase, config.url.as_str())?;
        let client = SecretsClient::new(&config.url).with_auth(crypto.auth_token());

        Ok(Self { crypto, client })
    }

    pub fn crypto(&self) -> &CryptoContext {
        &self.crypto
    }

    pub fn client(&self) -> &SecretsClient {
        &self.client
    }
}
