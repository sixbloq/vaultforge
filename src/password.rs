//! Password generation and strength estimation.
//!
//! Generation uses the operating system's CSPRNG (through `rand`) and
//! guarantees at least one character from every enabled class.

use rand::distributions::Alphanumeric;
use rand::seq::SliceRandom;
use rand::Rng;

const LOWER: &[u8] = b"abcdefghijkmnopqrstuvwxyz"; // no 'l'
const UPPER: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ"; // no 'I', 'O'
const DIGITS: &[u8] = b"23456789"; // no '0', '1'
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{}<>?";

/// Options for [`generate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GenerateOptions {
    pub length: usize,
    pub symbols: bool,
    pub ambiguous: bool,
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            length: 20,
            symbols: true,
            ambiguous: false,
        }
    }
}

/// Generates a random password satisfying the requested character classes.
///
/// Characters that are commonly confused with one another (`l/1/I`, `O/0`)
/// are excluded unless `options.ambiguous` is set.
pub fn generate(options: &GenerateOptions) -> String {
    let (lower, upper, digits, symbols): (&[u8], &[u8], &[u8], &[u8]) = if options.ambiguous {
        (
            b"abcdefghijklmnopqrstuvwxyz",
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZ",
            b"0123456789",
            SYMBOLS,
        )
    } else {
        (LOWER, UPPER, DIGITS, SYMBOLS)
    };

    let mut classes: Vec<&[u8]> = vec![lower, upper, digits];
    if options.symbols {
        classes.push(symbols);
    }
    let length = options.length.max(classes.len().max(8));

    let mut rng = rand::thread_rng();
    let mut password: Vec<u8> = Vec::with_capacity(length);

    // One guaranteed character per enabled class.
    for class in &classes {
        let idx = rng.gen_range(0..class.len());
        password.push(class[idx]);
    }
    // Rest from the union of all classes.
    let pool: Vec<u8> = classes.iter().flat_map(|c| c.iter().copied()).collect();
    while password.len() < length {
        let idx = rng.gen_range(0..pool.len());
        password.push(pool[idx]);
    }
    password.shuffle(&mut rng);
    String::from_utf8(password).expect("character classes are ASCII")
}

/// Generates a completely random alphanumeric string (e.g. for tokens).
pub fn random_token(length: usize) -> String {
    rand::thread_rng()
        .sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// Qualitative strength of a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Strength {
    VeryWeak,
    Weak,
    Fair,
    Strong,
    VeryStrong,
}

impl Strength {
    pub fn label(&self) -> &'static str {
        match self {
            Strength::VeryWeak => "very weak",
            Strength::Weak => "weak",
            Strength::Fair => "fair",
            Strength::Strong => "strong",
            Strength::VeryStrong => "very strong",
        }
    }
}

/// Estimates strength from length and character-class diversity (entropy-ish).
pub fn assess(password: &str) -> Strength {
    if password.is_empty() {
        return Strength::VeryWeak;
    }
    let mut pool = 0u32;
    if password.chars().any(|c| c.is_lowercase()) {
        pool += 26;
    }
    if password.chars().any(|c| c.is_uppercase()) {
        pool += 26;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if password.chars().any(|c| !c.is_alphanumeric()) {
        pool += 33;
    }
    let entropy = (password.chars().count() as f64) * (pool as f64).log2();
    match entropy {
        e if e < 28.0 => Strength::VeryWeak,
        e if e < 45.0 => Strength::Weak,
        e if e < 65.0 => Strength::Fair,
        e if e < 95.0 => Strength::Strong,
        _ => Strength::VeryStrong,
    }
}

/// Masks a password for display, keeping only whether it is set.
pub fn mask(password: &str) -> String {
    if password.is_empty() {
        String::new()
    } else {
        "••••••••".to_string() // fixed-length mask: leaks no length information
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_password_has_requested_length() {
        let pw = generate(&GenerateOptions {
            length: 32,
            ..Default::default()
        });
        assert_eq!(pw.chars().count(), 32);
    }

    #[test]
    fn generated_password_covers_all_classes() {
        for _ in 0..50 {
            let pw = generate(&GenerateOptions::default());
            assert!(pw.chars().any(|c| c.is_lowercase()), "no lower: {pw}");
            assert!(pw.chars().any(|c| c.is_uppercase()), "no upper: {pw}");
            assert!(pw.chars().any(|c| c.is_ascii_digit()), "no digit: {pw}");
            assert!(pw.chars().any(|c| !c.is_alphanumeric()), "no symbol: {pw}");
        }
    }

    #[test]
    fn generated_password_can_exclude_symbols() {
        let pw = generate(&GenerateOptions {
            symbols: false,
            ..Default::default()
        });
        assert!(pw.chars().all(|c| c.is_alphanumeric()));
    }

    #[test]
    fn generated_password_excludes_ambiguous_by_default() {
        for _ in 0..50 {
            let pw = generate(&GenerateOptions::default());
            assert!(!pw.contains(['l', '1', 'I', 'O', '0']), "{pw}");
        }
    }

    #[test]
    fn strength_increases_with_entropy() {
        assert_eq!(assess(""), Strength::VeryWeak);
        assert_eq!(assess("abc"), Strength::VeryWeak);
        assert!(assess("Tr7$kQ9!mZ2#vL8&pN4x") >= Strength::Strong);
        assert!(assess("aB3!") < assess("aB3!xY9#kQ7$mZ2&vL8p"));
    }

    #[test]
    fn mask_never_reveals_length() {
        assert_eq!(mask("a"), mask("a-very-long-password-123456789"));
    }
}
