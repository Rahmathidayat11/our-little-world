//! Profil, pasangan, avatar — setara `server-python/app/api/profile.py`.

use axum::extract::{Path, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::shared;
use crate::db;
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::security::MAX_COUPLE_MEMBERS;
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/users", get(users))
        .route("/couple", get(couple))
        .route("/couple/join", post(join_couple))
        .route("/users/:user_id/avatar", get(avatar))
        .route("/", get(me).put(update))
}

const CACHE_HEADER: &str = "private, max-age=31536000, immutable";

async fn users(
    Extension(current): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&current)?;
    let list = shared::users_in_couple_json(couple_id).await?;
    Ok(Json(json!(list)))
}

async fn couple(
    Extension(current): Extension<CurrentUser>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&current)?;
    let pool = db::get_pool().await?;

    let code: Option<String> = sqlx::query_scalar("SELECT code FROM couples WHERE id = $1")
        .bind(couple_id)
        .fetch_optional(pool)
        .await
        ?;

    let Some(code) = code else {
        return Err(AppError::not_found("Data pasangan tidak ditemukan."));
    };

    let member_count = shared::couple_member_count(couple_id).await?;
    let connected = member_count >= MAX_COUPLE_MEMBERS;

    Ok(Json(json!({
        "code": code,
        "member_count": member_count,
        "max_members": MAX_COUPLE_MEMBERS,
        "connected": connected,
    })))
}

#[derive(Deserialize)]
struct JoinPayload {
    code: String,
}

/// Hubungkan akun ini ke pasangan milik orang lain lewat kode pasangan.
/// Dipakai user yang mendaftar tanpa kode (punya pasangan kosong sendiri).
async fn join_couple(
    Extension(current): Extension<CurrentUser>,
    Json(payload): Json<JoinPayload>,
) -> Result<impl IntoResponse, AppError> {
    let code = crate::security::normalize_couple_code(&payload.code);
    if code.is_empty() {
        return Err(AppError::validation("Kode pasangan wajib diisi."));
    }

    let current_couple = couple_of(&current)?;
    let target_couple = shared::couple_by_code(&code)
        .await?
        .ok_or_else(|| AppError::forbidden("Kode pasangan salah."))?;

    if target_couple == current_couple {
        return Err(AppError::conflict("Kamu sudah berada di pasangan ini."));
    }

    if shared::couple_member_count(current_couple).await? >= MAX_COUPLE_MEMBERS {
        return Err(AppError::conflict(
            "Kamu sudah terhubung dengan pasangan. Keluar dulu sebelum bergabung ke pasangan lain.",
        ));
    }

    if shared::couple_member_count(target_couple).await? >= MAX_COUPLE_MEMBERS {
        return Err(AppError::forbidden(
            "Kode pasangan ini sudah dipakai. Setiap pasangan hanya untuk dua orang.",
        ));
    }

    let pool = db::get_pool().await?;
    let mut txn = pool.begin().await?;

    // Pindahkan seluruh konten milik pasangan lama ke pasangan tujuan.
    for table in [
        "memories",
        "letters",
        "open_when",
        "activities",
        "important_dates",
        "surprises",
        "songs",
    ] {
        sqlx::query(&format!("UPDATE {table} SET couple_id = $1 WHERE couple_id = $2"))
            .bind(target_couple)
            .bind(current_couple)
            .execute(&mut *txn)
            .await?;
    }

    sqlx::query("UPDATE users SET couple_id = $1 WHERE id = $2")
        .bind(target_couple)
        .bind(current.id)
        .execute(&mut *txn)
        .await?;

    // Pasangan lama kini kosong → hapus (konten harian ikut terhapus via cascade).
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE couple_id = $1")
        .bind(current_couple)
        .fetch_one(&mut *txn)
        .await?;
    if remaining == 0 {
        sqlx::query("DELETE FROM couples WHERE id = $1")
            .bind(current_couple)
            .execute(&mut *txn)
            .await?;
    }

    txn.commit().await?;

    let member_count = shared::couple_member_count(target_couple).await?;
    Ok(Json(json!({
        "code": code,
        "member_count": member_count,
        "max_members": MAX_COUPLE_MEMBERS,
        "connected": member_count >= MAX_COUPLE_MEMBERS,
    })))
}

async fn avatar(
    Extension(current): Extension<CurrentUser>,
    Path(user_id): Path<i64>,
) -> Result<Response, AppError> {
    let couple_id = couple_of(&current)?;
    let pool = db::get_pool().await?;

    let data_url: Option<String> = sqlx::query_scalar(
        "SELECT avatar FROM users WHERE id = $1 AND couple_id = $2",
    )
    .bind(user_id)
    .bind(couple_id)
    .fetch_optional(pool)
    .await
    ?;

    let Some(data_url) = data_url else {
        return Err(AppError::not_found("Foto profil tidak ditemukan."));
    };

    let Some((mime, bytes)) = crate::api::image_payload(&data_url) else {
        return Err(AppError::validation("Format foto profil tidak dikenali."));
    };

    let mut response = ([(header::CONTENT_TYPE, mime)], bytes).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static(CACHE_HEADER),
    );
    Ok(response)
}

async fn me(
    Extension(current): Extension<CurrentUser>,
) -> Result<impl IntoResponse, AppError> {
    let user = shared::public_user_json_by_id(current.id).await?;
    let user = user.ok_or_else(|| AppError::not_found("Profil tidak ditemukan."))?;
    Ok(Json(user))
}

#[derive(Deserialize)]
struct ProfilePayload {
    display_name: Option<String>,
    avatar: Option<String>,
    bio: Option<String>,
}

async fn update(
    Extension(current): Extension<CurrentUser>,
    State(state): State<AppState>,
    Json(payload): Json<ProfilePayload>,
) -> Result<impl IntoResponse, AppError> {
    let pool = db::get_pool().await?;

    // Ambil existing untuk merge.
    let existing = sqlx::query_as::<_, (Option<String>, Option<String>)>(
        "SELECT avatar, bio FROM users WHERE id = $1",
    )
    .bind(current.id)
    .fetch_optional(pool)
    .await
    ?
    .ok_or_else(|| AppError::not_found("Profil tidak ditemukan."))?;
    let (old_avatar, old_bio) = existing;

    let display_name = match payload.display_name.as_deref() {
        Some(d) if d.trim().is_empty() => {
            return Err(AppError::validation("Nama tampilan tidak boleh kosong."));
        }
        Some(d) => d.trim().to_string(),
        None => current.display_name.clone(),
    };
    if display_name.trim().is_empty() {
        return Err(AppError::validation("Nama tampilan tidak boleh kosong."));
    }
    if display_name.chars().count() > 200 {
        return Err(AppError::validation("Nama tampilan terlalu panjang."));
    }

    // Field nullable: string kosong eksplisit berarti hapus (dipakai tombol "Hapus Foto").
    let avatar = match payload.avatar.as_deref() {
        Some(a) if a.trim().is_empty() => None,
        Some(a) => {
            state.limiters.upload.hit(&format!("upload:{}", current.id))?;
            if !crate::api::is_valid_image_data_url(a) {
                return Err(AppError::validation("Format foto profil tidak dikenali."));
            }
            Some(a.trim().to_string())
        }
        None => old_avatar,
    };

    let bio = match payload.bio.as_deref() {
        Some(b) => {
            let b = b.trim();
            if b.is_empty() {
                None
            } else {
                Some(b.to_string())
            }
        }
        None => old_bio,
    };
    if let Some(ref b) = bio {
        if b.chars().count() > 20_000 {
            return Err(AppError::validation("Bio terlalu panjang."));
        }
    }

    sqlx::query(
        "UPDATE users SET display_name = $2, avatar = $3, bio = $4 WHERE id = $1",
    )
    .bind(current.id)
    .bind(display_name)
    .bind(avatar)
    .bind(bio)
    .execute(pool)
    .await
    ?;

    let user = shared::public_user_json_by_id(current.id).await?
        .ok_or_else(|| AppError::not_found("Profil tidak ditemukan."))?;
    Ok(Json(user))
}
