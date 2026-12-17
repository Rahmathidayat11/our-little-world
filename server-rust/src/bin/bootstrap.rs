//! Bootstrap CLI: buat pasangan + akun pertama.
//! Setara `python -m app.bootstrap` pada backend Python.
//!
//! Pemakaian:
//!   olw-bootstrap --username <u> --password <p> [--display-name <n>]
//!
//! Bila pasangan + user sudah ada (username sama), hanya menampilkan kode.
//! Output kode pasangan dicetak ke stdout agar mudah dilihat.

use std::collections::HashMap;

use sqlx::Row;

use anyhow::Context;

/// Minimal parser argumen (tanpa crate tambahan).
fn parse_args() -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut args = std::env::args().skip(1);
    while let Some(k) = args.next() {
        let key = k.trim_start_matches('-').trim_start_matches('-').to_string();
        if let Some(v) = args.next() {
            map.insert(key, v);
        } else {
            map.insert(key, String::new());
        }
    }
    map
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let args = parse_args();
    let username = args
        .get("username")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Argumen --username wajib ada."))?;
    let password = args
        .get("password")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Argumen --password wajib ada."))?;
    let display_name = args
        .get("display-name")
        .cloned()
        .unwrap_or_else(|| username.clone());

    // Normalisasi sama seperti register.
    let username = username.trim().to_lowercase();
    if username.len() < 3 || username.len() > 32 {
        anyhow::bail!("Username harus 3–32 karakter.");
    }
    if password.len() < 8 {
        anyhow::bail!("Password minimal 8 karakter.");
    }

    olw_server::db::init_schema()
        .await
        .context("Gagal inisialisasi skema database.")?;

    let pool = olw_server::db::get_pool().await?;

    // Sudah ada username? → tampilkan kode pasangan yang ada.
    let existing = sqlx::query(
        "SELECT u.id, u.couple_id, c.code \
         FROM users u JOIN couples c ON c.id = u.couple_id \
         WHERE lower(u.username) = lower($1) LIMIT 1",
    )
    .bind(&username)
    .fetch_optional(pool)
    .await?;

    if let Some(row) = existing {
        let couple_id: i64 = row.try_get("couple_id")?;
        let code: String = row.try_get("code")?;
        println!("User \"{username}\" sudah ada. Kode pasangan: {code} (couple_id={couple_id})");
        return Ok(());
    }

    // Hash password dengan Argon2id (sama seperti register baru).
    let password_hash = olw_server::security::hash_password(&password)
        .context("Gagal membuat hash password.")?;

    let (couple_id, user_id, code) =
        olw_server::api::shared::create_couple_with_user(&username, &password_hash, &display_name)
            .await
            .context("Gagal membuat pasangan + user.")?;

    println!("Pasangan dibuat!");
    println!("- Kode pasangan : {code}");
    println!("- Couple ID     : {couple_id}");
    println!("- User ID       : {user_id}");
    println!("- Username      : {username}");
    println!("- Display name  : {display_name}");
    println!();
    println!("Gunakan kode pasangan itu untuk menghubungkan akun kedua (via /api/auth/register).");

    Ok(())
}
