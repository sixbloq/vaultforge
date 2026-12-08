//! Application error types.
//!
//! `VaultError` is the typed public error for the library. The CLI layer
//! converts it into `anyhow::Result` for concise user-facing messages.

use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VaultError {
    #[error("incorrect master password")]
    WrongPassword,

    #[error("vault already exists at {0} (use a different --vault path or delete it first)")]
    VaultExists(String),

    #[error("vault not found at {0} (create one with `vaultforge init`)")]
    VaultNotFound(String),

    #[error("entry not found: {0}")]
    EntryNotFound(String),

    #[error("an entry named '{0}' already exists")]
    DuplicateEntry(String),

    #[error("invalid vault file: {0}")]
    InvalidVault(String),

    #[error("cryptographic operation failed: {0}")]
    Crypto(String),

    #[error("io error: {0}")]
    Io(String),
}

impl From<std::io::Error> for VaultError {
    fn from(e: std::io::Error) -> Self {
        VaultError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for VaultError {
    fn from(e: serde_json::Error) -> Self {
        VaultError::InvalidVault(e.to_string())
    }
}
