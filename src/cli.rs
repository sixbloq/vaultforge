//! Command-line interface definition (clap derive).

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(
    name = "vaultforge",
    version,
    about = "A secure, encrypted password manager",
    long_about = "VaultForge stores your credentials in a single encrypted vault file \
                  (Argon2id + AES-256-GCM). Your master password never leaves your machine \
                  and is never stored anywhere."
)]
pub struct Cli {
    /// Path to the vault file (overrides $VAULTFORGE_VAULT and the default path).
    #[arg(long, global = true, value_name = "PATH")]
    pub vault: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create a new, empty vault.
    Init,
    /// Add a new entry to the vault.
    Add(AddArgs),
    /// List all entries (passwords are never shown).
    List,
    /// Show one entry. Password is masked unless --show is given.
    Show(ShowArgs),
    /// Update fields of an existing entry.
    Update(UpdateArgs),
    /// Remove an entry from the vault.
    Remove(RemoveArgs),
    /// Generate a strong random password and print it (nothing is stored).
    Generate(GenerateArgs),
    /// Show vault metadata (format, KDF parameters, entry count).
    Info,
    /// Change the master password (re-encrypts the vault with a fresh salt).
    ChangePassword,
}

#[derive(Debug, clap::Args)]
pub struct AddArgs {
    /// Service or site name, e.g. github.com
    #[arg(short, long)]
    pub service: String,
    /// Username, email or account identifier
    #[arg(short, long)]
    pub username: String,
    /// URL of the service (optional)
    #[arg(short, long)]
    pub url: Option<String>,
    /// Free-form notes (optional)
    #[arg(short, long)]
    pub notes: Option<String>,
    /// Comma-separated tags, e.g. work,vpn
    #[arg(short, long)]
    pub tags: Option<String>,
    /// Generate the password instead of prompting for one
    #[arg(short, long)]
    pub generate: bool,
    /// Length of the generated password (with --generate)
    #[arg(long, default_value_t = 20)]
    pub length: usize,
}

#[derive(Debug, clap::Args)]
pub struct ShowArgs {
    /// Service name, username or entry id
    pub query: String,
    /// Reveal the password instead of showing a fixed mask
    #[arg(short, long)]
    pub show: bool,
}

#[derive(Debug, clap::Args)]
pub struct UpdateArgs {
    /// Service name, username or entry id
    pub query: String,
    /// New username
    #[arg(short, long)]
    pub username: Option<String>,
    /// New URL
    #[arg(short, long)]
    pub url: Option<String>,
    /// New notes
    #[arg(short, long)]
    pub notes: Option<String>,
    /// Replace the password (prompted)
    #[arg(short, long)]
    pub password: bool,
    /// Generate a new password
    #[arg(short, long)]
    pub generate: bool,
    /// Length of the generated password (with --generate)
    #[arg(long, default_value_t = 20)]
    pub length: usize,
}

#[derive(Debug, clap::Args)]
pub struct RemoveArgs {
    /// Service name, username or entry id
    pub query: String,
    /// Skip the confirmation prompt
    #[arg(short, long)]
    pub force: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum PasswordStyle {
    /// All character classes, no ambiguous characters (default)
    Readable,
    /// All character classes including ambiguous ones
    Full,
    /// Letters and digits only
    Alphanumeric,
    /// Lowercase letters and digits only
    Simple,
}

#[derive(Debug, clap::Args)]
pub struct GenerateArgs {
    /// Desired length
    #[arg(short, long, default_value_t = 20)]
    pub length: usize,
    /// Character style
    #[arg(short, long, value_enum, default_value_t = PasswordStyle::Readable)]
    pub style: PasswordStyle,
}
