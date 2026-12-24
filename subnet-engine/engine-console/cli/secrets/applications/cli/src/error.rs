use thiserror::Error;

#[derive(Debug, Error)]
pub enum CliError {
    #[error("Secret '{name}' not found in .env.secrets")]
    SecretNotFound { name: String },

    #[error(
        "Secret '{name}' already exists. Use `secrets rotate {name}` to update its value."
    )]
    SecretAlreadyExists { name: String },

    #[error("Encryption failed: {reason}")]
    EncryptionFailed { reason: String },

    #[error("Decryption failed for '{name}': {reason}")]
    DecryptionFailed { name: String, reason: String },

    #[error("Decryption failed: {0}")]
    DecryptionError(String),

    #[error("Unsupported KDF version 0x{0:02x}. Try updating secrets.")]
    UnsupportedKdfVersion(u8),

    #[error("HTTP request failed")]
    HttpRequest(#[source] reqwest::Error),

    #[error("Server rejected the payload (empty or invalid)")]
    BadRequest,

    #[error("Unauthorized — missing or invalid credentials")]
    Unauthorized,

    #[error("Forbidden — wrong passphrase for this project")]
    Forbidden,

    #[error("Rate limited — try again later")]
    RateLimited,

    #[error("Secret '{name}' ({id}) not found on server")]
    NotFoundOnServer { name: String, id: String },

    #[error("Unexpected server status: {0}")]
    UnexpectedStatus(String),

    #[error("Invalid server response: {0}")]
    InvalidResponse(String),

    #[error("Invalid base64: {0}")]
    Base64(String),

    #[error("Failed to read .env.secrets")]
    EnvSecretsRead(#[source] std::io::Error),

    #[error("Malformed .env.secrets at line {line}: '{content}'")]
    EnvSecretsMalformed { line: usize, content: String },

    #[error("Failed to write .env.secrets")]
    EnvSecretsWrite(#[source] std::io::Error),

    #[error("Failed to read .env")]
    EnvRead(#[source] std::io::Error),

    #[error("Failed to write .env")]
    EnvWrite(#[source] std::io::Error),

    #[error("User input failed: {0}")]
    Input(String),

    #[error("No .env file found. The import command requires an existing .env file in the current directory.")]
    NoEnvFile,

    #[error("Secret not found — it may have expired or been deleted.")]
    SecretExpiredOrNotFound,

    #[error("Invalid duration '{0}'. Use formats like 30m, 1h, 24h, or 7d.")]
    InvalidDuration(String),

    #[error("No {0} found — run `secrets init` to create a project or `secrets join <link>` to join one.")]
    MissingConfig(String),

    #[error("Failed to write .secretsrc")]
    ConfigWrite(#[source] std::io::Error),

    #[error("Failed to read config")]
    ConfigRead(#[source] std::io::Error),

    #[error("Invalid config format")]
    ConfigParse(#[source] serde_json::Error),

    #[error("Missing 'passphrase' in .secretsrc")]
    MissingPassphrase,

    #[error("Secret '{name}' contains newlines. Multiline values are not supported in .env format. Base64-encode the value before storing, or manage it outside secrets.")]
    MultilineValue { name: String },

    #[error("Invalid share target: {0}")]
    InvalidShareTarget(String),

    #[error("Invalid URL in config: {0}")]
    ConfigInvalidUrl(#[from] url::ParseError),

    #[error("Cannot prompt for value: not running interactively. Run this command in a terminal, or use `secrets import` for bulk uploads.")]
    NotATerminal,

    #[error("Pull would replace the local values listed above, but this isn't an interactive terminal to confirm. Re-run with `secrets pull --yes` to replace them.")]
    PullNeedsConfirmation,

    #[error("No command given. Usage: secrets run -- <command> [args...]")]
    MissingCommand,

    #[error("Failed to run '{program}': {source}")]
    CommandFailed {
        program: String,
        #[source]
        source: std::io::Error,
    },

    #[error("This is a zero-knowledge link — it needs the decryption key after '#'. Paste the complete link, including the #k=... part.")]
    MissingFragmentKey,

    #[error("This server doesn't support zero-knowledge sharing (no /v1/ephemeral endpoint). Update your Secrets server, or use an older CLI version against it.")]
    ServerMissingZkEndpoint,

    #[error("{cause}\nThis was a one-time secret — it has now been consumed, so the sender must share a new link.")]
    SelfDestructedSecretUnreadable { cause: Box<CliError> },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_config_error_mentions_init_and_join() {
        let err = CliError::MissingConfig(".secretsrc".to_string());
        let msg = err.to_string();
        assert!(msg.contains("init"), "error should mention init: {msg}");
        assert!(msg.contains("join"), "error should mention join: {msg}");
        assert!(
            msg.contains(".secretsrc"),
            "error should mention .secretsrc: {msg}"
        );
    }
}
