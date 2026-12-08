//! Cryptographic primitives.
//!
//! * Key derivation: **Argon2id** (memory-hard, OWASP-recommended parameters)
//! * Encryption: **AES-256-GCM** (authenticated encryption, random 96-bit nonce)
//!
//! The master password is never stored. Only the Argon2id salt and the
//! parameters needed to re-derive the key are written to disk, alongside
//! the AES-GCM nonce and ciphertext.

use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use rand::RngCore;
use zeroize::{Zeroize, Zeroizing};

use crate::error::VaultError;

/// Parameters persisted in the vault header so a vault can be re-opened
/// (and re-encrypted with stronger parameters later) without guessing them.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct KdfParams {
    pub algorithm: String,
    pub salt: String, // base64
    pub m_cost: u32,
    pub t_cost: u32,
    pub p_cost: u32,
    pub key_len: usize,
}

impl Default for KdfParams {
    fn default() -> Self {
        // OWASP second recommendation for Argon2id: m=19 MiB, t=2, p=1.
        Self {
            algorithm: "argon2id".to_string(),
            salt: String::new(),
            m_cost: 19_456,
            t_cost: 2,
            p_cost: 1,
            key_len: 32,
        }
    }
}

/// Random nonce for AES-GCM (96 bits, as specified for GCM).
pub const NONCE_LEN: usize = 12;
/// Size of the Argon2id salt in bytes.
pub const SALT_LEN: usize = 16;

fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    rand::thread_rng().fill_bytes(&mut buf);
    buf
}

/// Generates fresh KDF parameters with a new random salt.
pub fn fresh_kdf_params() -> KdfParams {
    let salt = random_bytes::<SALT_LEN>();
    KdfParams {
        salt: BASE64.encode(salt),
        ..KdfParams::default()
    }
}

/// Derives a 32-byte AES key from `password` and `params` using Argon2id.
///
/// The `PasswordHash` produced by the `argon2` crate is used as a
/// well-tested PHC-string implementation; its hash output is the key.
pub fn derive_key(password: &str, params: &KdfParams) -> Result<Zeroizing<[u8; 32]>, VaultError> {
    if params.algorithm != "argon2id" {
        return Err(VaultError::Crypto(format!(
            "unsupported KDF algorithm: {}",
            params.algorithm
        )));
    }
    let salt_bytes = BASE64
        .decode(&params.salt)
        .map_err(|e| VaultError::Crypto(format!("invalid salt: {e}")))?;
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|e| VaultError::Crypto(format!("invalid salt encoding: {e}")))?;

    let argon2 = Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(
            params.m_cost,
            params.t_cost,
            params.p_cost,
            Some(params.key_len),
        )
        .map_err(|e| VaultError::Crypto(e.to_string()))?,
    );
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| VaultError::Crypto(e.to_string()))?;

    let mut key = Zeroizing::new([0u8; 32]);
    let raw = hash
        .hash
        .ok_or_else(|| VaultError::Crypto("argon2 produced no hash".into()))?;
    if raw.as_bytes().len() != 32 {
        return Err(VaultError::Crypto("unexpected derived key length".into()));
    }
    key.copy_from_slice(raw.as_bytes());
    Ok(key)
}

/// Encrypts `plaintext` with AES-256-GCM under a fresh random nonce.
/// Returns `(nonce_b64, ciphertext_b64)`.
pub fn encrypt(key: &[u8; 32], plaintext: &[u8]) -> Result<(String, String), VaultError> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce_bytes = random_bytes::<NONCE_LEN>();
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext)
        .map_err(|e| VaultError::Crypto(e.to_string()))?;
    Ok((BASE64.encode(nonce_bytes), BASE64.encode(ciphertext)))
}

/// Decrypts AES-256-GCM `ciphertext_b64`. Any authentication failure —
/// wrong password, tampered file, wrong nonce — maps to `WrongPassword`,
/// because GCM cannot (and should not) distinguish those cases.
pub fn decrypt(
    key: &[u8; 32],
    nonce_b64: &str,
    ciphertext_b64: &str,
) -> Result<Zeroizing<Vec<u8>>, VaultError> {
    let nonce_bytes = BASE64
        .decode(nonce_b64)
        .map_err(|_| VaultError::WrongPassword)?;
    if nonce_bytes.len() != NONCE_LEN {
        return Err(VaultError::InvalidVault(
            "nonce has wrong length".to_string(),
        ));
    }
    let ciphertext = BASE64
        .decode(ciphertext_b64)
        .map_err(|_| VaultError::WrongPassword)?;
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ciphertext.as_ref())
        .map_err(|_| VaultError::WrongPassword)?;
    Ok(Zeroizing::new(plaintext))
}

/// Encodes raw bytes as base64 (re-exported for the vault format).
pub fn b64_encode(data: &[u8]) -> String {
    BASE64.encode(data)
}

/// Wipes a byte buffer (best-effort secret hygiene).
pub fn wipe(buf: &mut [u8]) {
    buf.zeroize();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_params() -> KdfParams {
        // Cheap parameters keep unit tests fast; production uses the defaults.
        KdfParams {
            m_cost: 256,
            t_cost: 1,
            p_cost: 1,
            ..fresh_kdf_params()
        }
    }

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let params = test_params();
        let key = derive_key("correct horse battery staple", &params).unwrap();
        let (nonce, ct) = encrypt(&key, b"hello vault").unwrap();
        let pt = decrypt(&key, &nonce, &ct).unwrap();
        assert_eq!(&*pt, b"hello vault");
    }

    #[test]
    fn wrong_password_cannot_decrypt() {
        let params = test_params();
        let key = derive_key("right password", &params).unwrap();
        let wrong = derive_key("wrong password", &params).unwrap();
        let (nonce, ct) = encrypt(&key, b"secret").unwrap();
        assert_eq!(decrypt(&wrong, &nonce, &ct), Err(VaultError::WrongPassword));
    }

    #[test]
    fn tampered_ciphertext_cannot_decrypt() {
        let params = test_params();
        let key = derive_key("pw", &params).unwrap();
        let (nonce, ct) = encrypt(&key, b"secret").unwrap();
        let mut raw = BASE64.decode(&ct).unwrap();
        raw[0] ^= 0xFF;
        let tampered = BASE64.encode(raw);
        assert_eq!(
            decrypt(&key, &nonce, &tampered),
            Err(VaultError::WrongPassword)
        );
    }

    #[test]
    fn fresh_nonces_differ() {
        let params = test_params();
        let key = derive_key("pw", &params).unwrap();
        let (n1, _) = encrypt(&key, b"x").unwrap();
        let (n2, _) = encrypt(&key, b"x").unwrap();
        assert_ne!(n1, n2);
    }

    #[test]
    fn derive_key_rejects_unknown_algorithm() {
        let mut params = test_params();
        params.algorithm = "md5".to_string();
        assert!(derive_key("pw", &params).is_err());
    }
}
