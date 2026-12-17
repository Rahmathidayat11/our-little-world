//! Primitif keamanan: hash password (Argon2id + verifikasi bcrypt untuk hash lama),
//! dan generate/memotong kode pasangan. Setara `server-python/app/security.py`.

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

pub const CODE_PREFIX: &str = "LOVE";
pub const CODE_LENGTH: usize = 6;
pub const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789"; // tanpa 0/O, 1/I/L
pub const MAX_COUPLE_MEMBERS: i64 = 2;
pub const MIN_PASSWORD_LENGTH: usize = 8;

/// Hash password baru dengan Argon2id (parameter setara Python: t=3, m=65536 KiB, p=2).
pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let password = &password.chars().take(4096).collect::<String>();
    let salt = SaltString::generate(&mut OsRng);
    let argon = Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, argon2::Params::new(65536, 3, 2, Some(32))
        .map_err(|e| anyhow::anyhow!("Argon2 params error: {e}"))?);
    Ok(argon.hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Hash password error: {e}"))?
        .to_string())
}

/// Verifikasi password terhadap hash (Argon2id atau bcrypt lama dari backend Node).
pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    if password.is_empty() || stored_hash.is_empty() {
        return false;
    }

    if stored_hash.starts_with("$argon2") {
        let password = &password.chars().take(4096).collect::<String>();
        let parsed = match PasswordHash::new(stored_hash) {
            Ok(p) => p,
            Err(_) => return false,
        };
        return Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok();
    }

    if stored_hash.starts_with("$2a$") || stored_hash.starts_with("$2b$") || stored_hash.starts_with("$2y$") {
        // Batasi panjang ke 72 byte (batas keras bcrypt).
        let candidate: Vec<u8> = password.as_bytes().iter().take(72).copied().collect();
        return bcrypt::verify(&candidate, stored_hash).unwrap_or(false);
    }

    false
}

/// True bila hash lama sebaiknya ditingkatkan ke Argon2id (selalu True untuk bcrypt).
pub fn needs_rehash(_stored_hash: &str) -> bool {
    true
}

/// Kode pasangan acak berformat `LOVE-XXXXXX`.
pub fn generate_couple_code() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let mut body = String::with_capacity(CODE_LENGTH);
    for _ in 0..CODE_LENGTH {
        let idx = rng.gen_range(0..CODE_ALPHABET.len());
        body.push(CODE_ALPHABET[idx] as char);
    }
    format!("{CODE_PREFIX}-{body}")
}

/// Normalisasi kode: huruf besar, hilangkan spasi.
pub fn normalize_couple_code(value: &str) -> String {
    value.trim().to_uppercase().chars().filter(|c| !c.is_whitespace()).collect()
}

/// Sidik jari token untuk log (sha256 32 hex) — tidak pernah dipakai kembali.
pub fn token_digest(token: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let out = hasher.finalize();
    out[..16].iter().map(|b| format!("{b:02x}")).collect()
}
