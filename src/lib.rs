//! VaultForge — a secure, encrypted password manager written in Rust.
//!
//! See the `README.md` in the repository for the full user guide
//! (English and Spanish) and `docs/ARCHITECTURE.md` for design notes.

pub mod cli;
pub mod crypto;
pub mod error;
pub mod password;
pub mod vault;

pub use error::VaultError;
pub use vault::{Entry, Vault, VaultData};
