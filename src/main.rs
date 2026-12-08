//! VaultForge CLI entry point.
//!
//! Prompts for the master password with hidden input (`rpassword`), so the
//! password never appears in shell history, process lists, or logs.

use std::io::Write;
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use clap::Parser;
use vaultforge::cli::{
    AddArgs, Cli, Command, GenerateArgs, PasswordStyle, RemoveArgs, ShowArgs, UpdateArgs,
};
use vaultforge::password::{assess, generate, mask, GenerateOptions};
use vaultforge::vault::{default_vault_path, Entry, Vault};

fn vault_path(cli: &Cli) -> PathBuf {
    cli.vault
        .as_deref()
        .map(PathBuf::from)
        .unwrap_or_else(default_vault_path)
}

fn prompt_master(prompt: &str) -> Result<String> {
    let pw = rpassword::prompt_password(prompt).context("failed to read password from terminal")?;
    if pw.is_empty() {
        return Err(anyhow!("password cannot be empty"));
    }
    Ok(pw)
}

fn open_vault(path: &std::path::Path) -> Result<Vault> {
    let pw = prompt_master("Master password: ")?;
    Vault::open(path, &pw).context("failed to open vault")
}

fn parse_tags(tags: &Option<String>) -> Vec<String> {
    tags.as_deref()
        .map(|t| {
            t.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn print_entry(entry: &Entry, reveal: bool) {
    println!("Service:   {}", entry.service);
    println!("Username:  {}", entry.username);
    if reveal {
        println!("Password:  {}", entry.password);
    } else {
        println!("Password:  {}", mask(&entry.password));
    }
    if let Some(url) = &entry.url {
        println!("URL:       {}", url);
    }
    if !entry.tags.is_empty() {
        println!("Tags:      {}", entry.tags.join(", "));
    }
    if let Some(notes) = &entry.notes {
        println!("Notes:     {}", notes);
    }
    println!("Created:   {}", entry.created_at);
    println!("Updated:   {}", entry.updated_at);
    println!("ID:        {}", entry.id);
}

fn generate_with_style(args: &GenerateArgs) -> String {
    match args.style {
        PasswordStyle::Readable => generate(&GenerateOptions {
            length: args.length,
            ..Default::default()
        }),
        PasswordStyle::Full => generate(&GenerateOptions {
            length: args.length,
            ambiguous: true,
            ..Default::default()
        }),
        PasswordStyle::Alphanumeric => generate(&GenerateOptions {
            length: args.length,
            symbols: false,
            ..Default::default()
        }),
        PasswordStyle::Simple => vaultforge::password::random_token(args.length.max(8))
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { 'x' })
            .collect(),
    }
}

fn cmd_init(path: &std::path::Path) -> Result<()> {
    let pw = prompt_master("Choose a master password: ")?;
    let confirm = prompt_master("Confirm master password: ")?;
    if pw != confirm {
        return Err(anyhow!("passwords do not match"));
    }
    if pw.chars().count() < 8 {
        eprintln!("warning: master passwords under 8 characters are weak — consider a passphrase");
    }
    Vault::create(path, &pw).context("failed to create vault")?;
    println!("Vault created at {}", path.display());
    println!("Keep your master password safe: it cannot be recovered.");
    Ok(())
}

fn cmd_add(path: &std::path::Path, args: AddArgs) -> Result<()> {
    let master = prompt_master("Master password: ")?;
    let mut vault = Vault::open(path, &master).context("failed to open vault")?;

    let password: String = if args.generate {
        let pw = generate(&GenerateOptions {
            length: args.length,
            ..Default::default()
        });
        println!("Generated password: {}", pw);
        println!(
            "Strength: {} (assess before trusting it elsewhere)",
            assess(&pw).label()
        );
        pw
    } else {
        let pw = rpassword::prompt_password("Entry password: ")
            .context("failed to read entry password")?;
        if pw.is_empty() {
            return Err(anyhow!("entry password cannot be empty"));
        }
        pw
    };

    let mut entry = Entry::new(&args.service, &args.username, &password);
    entry.url = args.url.clone();
    entry.notes = args.notes.clone();
    entry.tags = parse_tags(&args.tags);

    vault.data.add(entry).context("failed to add entry")?;
    vault.save(&master).context("failed to save vault")?;
    println!("Entry '{}' added.", args.service);
    Ok(())
}

fn cmd_list(path: &std::path::Path) -> Result<()> {
    let vault = open_vault(path)?;
    if vault.data.entries.is_empty() {
        println!("Vault is empty. Add an entry with `vaultforge add --service … --username …`.");
        return Ok(());
    }
    println!(
        "{:<28} {:<32} {:<20} TAGS",
        "SERVICE", "USERNAME", "UPDATED"
    );
    println!("{}", "-".repeat(96));
    for e in &vault.data.entries {
        println!(
            "{:<28} {:<32} {:<20} {}",
            truncate(&e.service, 27),
            truncate(&e.username, 31),
            truncate(&e.updated_at, 19),
            e.tags.join(",")
        );
    }
    println!(
        "\n{} entr{} total.",
        vault.data.entries.len(),
        if vault.data.entries.len() == 1 {
            "y"
        } else {
            "ies"
        }
    );
    Ok(())
}

fn cmd_show(path: &std::path::Path, args: ShowArgs) -> Result<()> {
    let vault = open_vault(path)?;
    let entry = vault
        .data
        .find(&args.query)
        .ok_or_else(|| anyhow!("entry not found: {}", args.query))?;
    print_entry(entry, args.show);
    if !args.show {
        println!(
            "Strength:  {} (re-run with --show to reveal)",
            assess(&entry.password).label()
        );
    }
    Ok(())
}

fn cmd_update(path: &std::path::Path, args: UpdateArgs) -> Result<()> {
    let master = prompt_master("Master password: ")?;
    let mut vault = Vault::open(path, &master).context("failed to open vault")?;
    let id = vault
        .data
        .find(&args.query)
        .map(|e| e.id.clone())
        .ok_or_else(|| anyhow!("entry not found: {}", args.query))?;

    let entry = vault
        .data
        .entries
        .iter_mut()
        .find(|e| e.id == id)
        .expect("entry exists (looked up above)");

    if let Some(u) = &args.username {
        entry.username = u.clone();
    }
    if let Some(u) = &args.url {
        entry.url = Some(u.clone());
    }
    if let Some(n) = &args.notes {
        entry.notes = Some(n.clone());
    }
    if args.generate {
        let pw = generate(&GenerateOptions {
            length: args.length,
            ..Default::default()
        });
        println!("Generated password: {}", pw);
        entry.password = pw;
    } else if args.password {
        entry.password = rpassword::prompt_password("New entry password: ")
            .context("failed to read new password")?;
    }
    entry.updated_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();

    vault.save(&master).context("failed to save vault")?;
    println!("Entry updated.");
    Ok(())
}

fn cmd_remove(path: &std::path::Path, args: RemoveArgs) -> Result<()> {
    let master = prompt_master("Master password: ")?;
    let mut vault = Vault::open(path, &master).context("failed to open vault")?;
    let service = vault
        .data
        .find(&args.query)
        .map(|e| e.service.clone())
        .ok_or_else(|| anyhow!("entry not found: {}", args.query))?;

    if !args.force {
        print!("Remove '{}' permanently? [y/N] ", service);
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer)?;
        if !matches!(
            answer.trim().to_lowercase().as_str(),
            "y" | "yes" | "s" | "sí"
        ) {
            println!("Aborted.");
            return Ok(());
        }
    }
    vault
        .data
        .remove(&args.query)
        .context("failed to remove entry")?;
    vault.save(&master).context("failed to save vault")?;
    println!("Entry '{}' removed.", service);
    Ok(())
}

fn cmd_generate(args: GenerateArgs) -> Result<()> {
    let pw = generate_with_style(&args);
    println!("{}", pw);
    eprintln!(
        "strength: {} · length: {}",
        assess(&pw).label(),
        pw.chars().count()
    );
    Ok(())
}

fn cmd_info(path: &std::path::Path) -> Result<()> {
    let vault = open_vault(path)?;
    let kdf = vault.kdf_params();
    println!("VaultForge vault");
    println!("  Path:          {}", vault.path().display());
    println!(
        "  Format:        version {}",
        vaultforge::vault::FORMAT_VERSION
    );
    println!(
        "  KDF:           {} (m={} KiB, t={}, p={})",
        kdf.algorithm, kdf.m_cost, kdf.t_cost, kdf.p_cost
    );
    println!("  Cipher:        AES-256-GCM");
    println!("  Entries:       {}", vault.data.entries.len());
    Ok(())
}

fn cmd_change_password(path: &std::path::Path) -> Result<()> {
    let old = prompt_master("Current master password: ")?;
    let mut vault = Vault::open(path, &old).context("failed to open vault")?;
    let new = prompt_master("New master password: ")?;
    let confirm = prompt_master("Confirm new master password: ")?;
    if new != confirm {
        return Err(anyhow!("passwords do not match"));
    }
    vault
        .change_password(&old, &new)
        .context("failed to change master password")?;
    println!("Master password changed and vault re-encrypted with a fresh salt.");
    Ok(())
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!(
            "{}…",
            s.chars().take(max.saturating_sub(1)).collect::<String>()
        )
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let path = vault_path(&cli);
    match cli.command {
        Command::Init => cmd_init(&path),
        Command::Add(args) => cmd_add(&path, args),
        Command::List => cmd_list(&path),
        Command::Show(args) => cmd_show(&path, args),
        Command::Update(args) => cmd_update(&path, args),
        Command::Remove(args) => cmd_remove(&path, args),
        Command::Generate(args) => cmd_generate(args),
        Command::Info => cmd_info(&path),
        Command::ChangePassword => cmd_change_password(&path),
    }
}
