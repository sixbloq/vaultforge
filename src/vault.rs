//! The encrypted vault: on-disk format and entry operations.
//!
//! On-disk format (version 1) is a JSON envelope:
//!
//! ```json
//! {
//!   "version": 1,
//!   "kdf": { "algorithm": "argon2id", "salt": "…", "m_cost": 19456,
//!            "t_cost": 2, "p_cost": 1, "key_len": 32 },
//!   "nonce": "…",
//!   "ciphertext": "…"
//! }
//! ```
//!
//! The ciphertext decrypts (AES-256-GCM) to a JSON [`VaultData`] document
//! holding the entries. Writes are atomic (temporary file + rename) and,
//! on Unix, the vault file is created with owner-only (`0600`) permissions.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroize;

use crate::crypto::{decrypt, derive_key, encrypt, fresh_kdf_params, KdfParams};
use crate::error::VaultError;

/// Current on-disk format version.
pub const FORMAT_VERSION: u32 = 1;

/// JSON envelope written to disk. Contains no secrets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultEnvelope {
    pub version: u32,
    pub kdf: KdfParams,
    pub nonce: String,
    pub ciphertext: String,
}

/// A single stored credential.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub service: String,
    pub username: String,
    pub password: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl Entry {
    pub fn new(service: &str, username: &str, password: &str) -> Self {
        let now = now_rfc3339();
        Self {
            id: Uuid::new_v4().to_string(),
            service: service.to_string(),
            username: username.to_string(),
            password: password.to_string(),
            url: None,
            notes: None,
            tags: Vec::new(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// Finds whether `query` matches this entry by id, service or username
    /// (case-insensitive substring match, exact match preferred by callers).
    pub fn matches(&self, query: &str) -> bool {
        let q = query.to_lowercase();
        self.id == query || self.service.to_lowercase() == q || self.username.to_lowercase() == q
    }
}

/// Decrypted vault contents.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VaultData {
    pub entries: Vec<Entry>,
}

impl VaultData {
    pub fn find(&self, query: &str) -> Option<&Entry> {
        // Exact id / service / username match first…
        if let Some(e) = self.entries.iter().find(|e| e.matches(query)) {
            return Some(e);
        }
        // …then a unique substring match.
        let q = query.to_lowercase();
        let mut hits = self.entries.iter().filter(|e| {
            e.service.to_lowercase().contains(&q) || e.username.to_lowercase().contains(&q)
        });
        let first = hits.next();
        match (first, hits.next()) {
            (Some(only), None) => Some(only),
            _ => None,
        }
    }

    pub fn add(&mut self, entry: Entry) -> Result<(), VaultError> {
        if self
            .entries
            .iter()
            .any(|e| e.service.eq_ignore_ascii_case(&entry.service))
        {
            return Err(VaultError::DuplicateEntry(entry.service));
        }
        self.entries.push(entry);
        Ok(())
    }

    pub fn remove(&mut self, query: &str) -> Result<Entry, VaultError> {
        let id = self
            .find(query)
            .map(|e| e.id.clone())
            .ok_or_else(|| VaultError::EntryNotFound(query.to_string()))?;
        let pos = self.entries.iter().position(|e| e.id == id).unwrap();
        Ok(self.entries.remove(pos))
    }
}

fn now_rfc3339() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Default vault path: `$VAULTFORGE_VAULT`, else
/// `$XDG_CONFIG_HOME/vaultforge/vault.json`, else `~/.config/vaultforge/vault.json`.
pub fn default_vault_path() -> PathBuf {
    if let Ok(p) = std::env::var("VAULTFORGE_VAULT") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    let config_dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    config_dir.join("vaultforge").join("vault.json")
}

/// An opened (unlocked) vault, tied to a file path.
pub struct Vault {
    path: PathBuf,
    pub data: VaultData,
    kdf: KdfParams,
}

impl Vault {
    /// Creates a new, empty vault at `path`. Fails if the file exists.
    pub fn create(path: &Path, master_password: &str) -> Result<Self, VaultError> {
        if path.exists() {
            return Err(VaultError::VaultExists(path.display().to_string()));
        }
        let vault = Vault {
            path: path.to_path_buf(),
            data: VaultData::default(),
            kdf: fresh_kdf_params(),
        };
        vault.save(master_password)?;
        Ok(vault)
    }

    /// Opens and decrypts the vault at `path`.
    pub fn open(path: &Path, master_password: &str) -> Result<Self, VaultError> {
        if !path.exists() {
            return Err(VaultError::VaultNotFound(path.display().to_string()));
        }
        let raw = std::fs::read_to_string(path)?;
        let envelope: VaultEnvelope =
            serde_json::from_str(&raw).map_err(|e| VaultError::InvalidVault(e.to_string()))?;
        if envelope.version != FORMAT_VERSION {
            return Err(VaultError::InvalidVault(format!(
                "unsupported format version {}",
                envelope.version
            )));
        }
        let key = derive_key(master_password, &envelope.kdf)?;
        let plaintext = decrypt(&key, &envelope.nonce, &envelope.ciphertext)?;
        let data: VaultData = serde_json::from_slice(&plaintext)
            .map_err(|e| VaultError::InvalidVault(e.to_string()))?;
        Ok(Vault {
            path: path.to_path_buf(),
            data,
            kdf: envelope.kdf,
        })
    }

    /// Re-encrypts and atomically writes the vault, with a fresh nonce
    /// (and a fresh salt when `rotate_salt` is set, e.g. on password change).
    pub fn save(&self, master_password: &str) -> Result<(), VaultError> {
        self.save_with(master_password, None)
    }

    fn save_with(
        &self,
        master_password: &str,
        new_kdf: Option<KdfParams>,
    ) -> Result<(), VaultError> {
        let kdf = new_kdf.unwrap_or_else(|| self.kdf.clone());
        let key = derive_key(master_password, &kdf)?;
        let plaintext = serde_json::to_vec(&self.data)?;
        let (nonce, ciphertext) = encrypt(&key, &plaintext)?;
        let envelope = VaultEnvelope {
            version: FORMAT_VERSION,
            kdf,
            nonce,
            ciphertext,
        };
        let rendered = serde_json::to_string_pretty(&envelope)?;
        atomic_write(&self.path, rendered.as_bytes())?;
        Ok(())
    }

    /// Changes the master password: re-derives with a fresh salt.
    pub fn change_password(
        &mut self,
        old_password: &str,
        new_password: &str,
    ) -> Result<(), VaultError> {
        let new_kdf = fresh_kdf_params();
        self.save_with(new_password, Some(new_kdf.clone()))?;
        self.kdf = new_kdf;
        let _ = old_password;
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn kdf_params(&self) -> &KdfParams {
        &self.kdf
    }
}

/// Writes `contents` to a sibling temporary file, fsyncs it, restricts
/// permissions, then renames it over `path` (atomic on the same filesystem).
fn atomic_write(path: &Path, contents: &[u8]) -> Result<(), VaultError> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = std::fs::File::create(&tmp)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
        }
        file.write_all(contents)?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Best-effort wiping of every password held in memory.
pub fn wipe_entry_passwords(data: &mut VaultData) {
    for entry in &mut data.entries {
        entry.password.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_vault() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("vault.json");
        (dir, path)
    }

    #[test]
    fn create_open_roundtrip() {
        let (_dir, path) = tmp_vault();
        {
            let mut v = Vault::create(&path, "master-password-123").unwrap();
            v.data
                .add(Entry::new("github.com", "sixbloq", "hunter2-secret"))
                .unwrap();
            v.save("master-password-123").unwrap();
        }
        let v = Vault::open(&path, "master-password-123").unwrap();
        assert_eq!(v.data.entries.len(), 1);
        assert_eq!(v.data.entries[0].password, "hunter2-secret");
    }

    #[test]
    fn open_with_wrong_password_fails() {
        let (_dir, path) = tmp_vault();
        Vault::create(&path, "right-password").unwrap();
        assert!(matches!(
            Vault::open(&path, "wrong-password"),
            Err(VaultError::WrongPassword)
        ));
    }

    #[test]
    fn create_refuses_to_overwrite() {
        let (_dir, path) = tmp_vault();
        Vault::create(&path, "pw-one-12345").unwrap();
        assert!(matches!(
            Vault::create(&path, "pw-two-12345"),
            Err(VaultError::VaultExists(_))
        ));
    }

    #[test]
    fn open_missing_vault_fails() {
        let (_dir, path) = tmp_vault();
        assert!(matches!(
            Vault::open(&path, "whatever"),
            Err(VaultError::VaultNotFound(_))
        ));
    }

    #[test]
    fn duplicate_service_is_rejected() {
        let mut data = VaultData::default();
        data.add(Entry::new("github.com", "a", "x")).unwrap();
        assert!(matches!(
            data.add(Entry::new("GitHub.com", "b", "y")),
            Err(VaultError::DuplicateEntry(_))
        ));
    }

    #[test]
    fn find_prefers_exact_match() {
        let mut data = VaultData::default();
        data.add(Entry::new("github.com", "alice", "x")).unwrap();
        data.add(Entry::new("gitlab.com", "alice", "y")).unwrap();
        assert_eq!(data.find("github.com").unwrap().username, "alice");
        assert_eq!(data.find("github").unwrap().service, "github.com");
    }

    #[test]
    fn change_password_rekeys_vault() {
        let (_dir, path) = tmp_vault();
        Vault::create(&path, "old-password-123").unwrap();
        let mut v = Vault::open(&path, "old-password-123").unwrap();
        v.change_password("old-password-123", "new-password-456")
            .unwrap();
        assert!(Vault::open(&path, "new-password-456").is_ok());
        assert!(matches!(
            Vault::open(&path, "old-password-123"),
            Err(VaultError::WrongPassword)
        ));
    }

    #[test]
    fn vault_file_contains_no_plaintext_password() {
        let (_dir, path) = tmp_vault();
        {
            let mut v = Vault::create(&path, "master-password-123").unwrap();
            v.data
                .add(Entry::new(
                    "example.com",
                    "bob",
                    "PLAINTEXT-SHOULD-NOT-APPEAR",
                ))
                .unwrap();
            v.save("master-password-123").unwrap();
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(!raw.contains("PLAINTEXT-SHOULD-NOT-APPEAR"));
        assert!(!raw.contains("master-password-123"));
    }
}
