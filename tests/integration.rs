//! End-to-end tests against the library API and the compiled binary.

use std::process::Command;

use vaultforge::password::{assess, generate, GenerateOptions, Strength};
use vaultforge::vault::{Entry, Vault};

#[test]
fn full_vault_lifecycle() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vault.json");

    // Create + add + persist
    let mut v = Vault::create(&path, "master-passphrase-1").unwrap();
    let mut entry = Entry::new("github.com", "sixbloq", "gh-token-secret");
    entry.url = Some("https://github.com".into());
    entry.tags = vec!["dev".into(), "work".into()];
    v.data.add(entry).unwrap();
    v.data
        .add(Entry::new("gitlab.com", "sixbloq", "gl-secret"))
        .unwrap();
    v.save("master-passphrase-1").unwrap();
    drop(v);

    // Reopen, find, remove
    let mut v = Vault::open(&path, "master-passphrase-1").unwrap();
    assert_eq!(v.data.entries.len(), 2);
    assert_eq!(
        v.data.find("github.com").unwrap().password,
        "gh-token-secret"
    );
    let removed = v.data.remove("gitlab").unwrap();
    assert_eq!(removed.service, "gitlab.com");
    v.save("master-passphrase-1").unwrap();
    assert_eq!(v.data.entries.len(), 1);
}

#[test]
fn generated_passwords_are_strong() {
    let pw = generate(&GenerateOptions::default());
    assert!(
        assess(&pw) >= Strength::Strong,
        "generated password too weak: {pw}"
    );
}

#[test]
fn binary_generate_command_works() {
    let output = Command::new(env!("CARGO_BIN_EXE_vaultforge"))
        .args(["generate", "--length", "24"])
        .output()
        .expect("binary runs");
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let pw = stdout.trim();
    assert_eq!(pw.chars().count(), 24, "unexpected generate output: {pw:?}");
    assert!(!pw.contains(char::is_whitespace));
}

#[test]
fn binary_help_lists_all_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_vaultforge"))
        .arg("--help")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    for cmd in [
        "init",
        "add",
        "list",
        "show",
        "update",
        "remove",
        "generate",
        "info",
        "change-password",
    ] {
        assert!(stdout.contains(cmd), "help is missing `{cmd}`:\n{stdout}");
    }
}
