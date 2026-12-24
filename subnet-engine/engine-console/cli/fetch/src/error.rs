//! Top-level error handling of the CLI.
//!
//! `run()` returns a `Result` and every failure funnels through
//! `exit_on_error`, the single handler that prints and exits with the code
//! associated with the failure kind.
//!
//! Exit codes are stable for scripts:
//! - 0: success
//! - 1: generic failure
//! - 2: usage error (clap)
//! - 3: configuration error
//! - 4: network/offline error
//! - 5: addon error
//! - 6: update error
//! - 7: not found

use std::fmt;

pub const EXIT_GENERIC: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_CONFIG: i32 = 3;
pub const EXIT_NETWORK: i32 = 4;
pub const EXIT_ADDON: i32 = 5;
pub const EXIT_UPDATE: i32 = 6;
pub const EXIT_NOT_FOUND: i32 = 7;

#[derive(Debug)]
pub enum FetchError {
    Fatal(String),
    CleanCache(String),
    GenConfig(String),
    Usage(String),
    Config(String),
    Network(String),
    Addon(String),
    Update(String),
    NotFound(String),
    /// Exit with a specific code without printing an extra message.
    Exit(i32),
}

impl FetchError {
    pub fn code(&self) -> i32 {
        match self {
            FetchError::Fatal(_) => EXIT_GENERIC,
            FetchError::CleanCache(_) => EXIT_GENERIC,
            FetchError::GenConfig(_) => EXIT_CONFIG,
            FetchError::Usage(_) => EXIT_USAGE,
            FetchError::Config(_) => EXIT_CONFIG,
            FetchError::Network(_) => EXIT_NETWORK,
            FetchError::Addon(_) => EXIT_ADDON,
            FetchError::Update(_) => EXIT_UPDATE,
            FetchError::NotFound(_) => EXIT_NOT_FOUND,
            FetchError::Exit(code) => *code,
        }
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FetchError::Fatal(msg) => write!(f, "Error: {}", msg),
            FetchError::CleanCache(msg) => write!(f, "Failed to clean cache: {}", msg),
            FetchError::GenConfig(msg) => write!(f, "Failed to generate config: {}", msg),
            FetchError::Usage(msg) => write!(f, "Error: {}", msg),
            FetchError::Config(msg) => write!(f, "Config error: {}", msg),
            FetchError::Network(msg) => write!(f, "Network error: {}", msg),
            FetchError::Addon(msg) => write!(f, "Addon error: {}", msg),
            FetchError::Update(msg) => write!(f, "Update error: {}", msg),
            FetchError::NotFound(msg) => write!(f, "Not found: {}", msg),
            FetchError::Exit(_) => Ok(()),
        }
    }
}

impl std::error::Error for FetchError {}

/// Prints the error (with its prefix) and exits with the matching code.
pub fn exit_on_error(result: Result<(), FetchError>) {
    if let Err(err) = result {
        let message = err.to_string();
        if !message.is_empty() {
            crate::runtime::error(message);
        }
        std::process::exit(err.code());
    }
}
