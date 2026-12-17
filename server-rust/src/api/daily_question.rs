//! Pertanyaan harian — setara `server-python/app/api/daily_question.py`.

use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::routing::post;
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::api::shared;
use crate::api::ts;
use crate::db;
use crate::dates::today_iso;
use crate::dates::validate_iso_date;
use crate::error::{AppError, ApiResult};
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/today", get(today))
        .route("/history", get(history))
        .route("/answer", post(answer))
}

#[derive(Deserialize)]
struct TodayQuery {
    date: Option<String>,
}

#[derive(Deserialize)]
struct HistoryQuery {
    limit: Option<String>,
}

#[derive(Deserialize)]
struct AnswerPayload {
    answer: Option<String>,
    date: Option<String>,
}

async fn today(
    Extension(user): Extension<CurrentUser>,
    query: Query<TodayQuery>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let date_str = query
        .date
        .as_deref()
        .filter(|d| !d.trim().is_empty())
        .map(|d| validate_iso_date(d).ok_or_else(|| AppError::validation("Tanggal tidak valid.")))
        .transpose()?
        .unwrap_or_else(today_iso);

    let question = shared::get_or_create_question(couple_id, &date_str).await?;
    let qid = question.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let answers = shared::answers_for_question(qid, couple_id).await?;

    let my_answer = answers
        .iter()
        .find(|a| a.get("user_id").and_then(|v| v.as_i64()) == Some(user.id))
        .cloned();

    Ok(Json(json!({
        "question": question,
        "answers": answers,
        "my_answer": my_answer,
    })))
}

async fn history(
    Extension(user): Extension<CurrentUser>,
    query: Query<HistoryQuery>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;

    let limit: i64 = match query.limit.as_deref() {
        Some(raw) => match raw.trim().parse::<i64>() {
            Ok(n) if (1..=100).contains(&n) => n,
            _ => return Err(AppError::validation("Batas tidak valid.")),
        },
        None => 30,
    };

    let pool = db::get_pool().await?;
    let rows = sqlx::query(
        "SELECT id, question, question_date, created_at \
         FROM daily_questions WHERE couple_id = $1 \
         ORDER BY question_date DESC LIMIT $2",
    )
    .bind(couple_id)
    .bind(limit)
    .fetch_all(pool)
    .await
    ?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        use sqlx::Row;
        let qid = r.try_get::<i64, _>("id")?;
        let answers = shared::answers_for_question(qid, couple_id).await?;
        out.push(json!({
            "id": qid,
            "question": r.try_get::<String, _>("question")?,
            "question_date": r.try_get::<String, _>("question_date")?,
            "created_at": ts(r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at")?),
            "answers": answers,
        }));
    }
    Ok(Json(json!(out)))
}

async fn answer(
    Extension(user): Extension<CurrentUser>,
    Json(payload): Json<AnswerPayload>,
) -> Result<impl IntoResponse, AppError> {
    let couple_id = couple_of(&user)?;

    let answer = payload.answer.as_deref().unwrap_or("").trim();
    if answer.is_empty() {
        return Err(AppError::validation("Jawaban tidak boleh kosong."));
    }
    if answer.chars().count() > 2_000 {
        return Err(AppError::validation("Jawaban terlalu panjang."));
    }

    let date_str = match payload.date.as_deref() {
        Some(d) if !d.trim().is_empty() => {
            validate_iso_date(d).ok_or_else(|| AppError::validation("Tanggal tidak valid."))?
        }
        _ => today_iso(),
    };

    let question = shared::get_or_create_question(couple_id, &date_str).await?;
    let qid = question.get("id").and_then(|v| v.as_i64()).unwrap_or(0);

    let pool = db::get_pool().await?;
    sqlx::query(
        "INSERT INTO daily_answers (couple_id, question_id, user_id, answer) \
         VALUES ($1, $2, $3, $4) \
         ON CONFLICT (question_id, user_id) DO UPDATE SET answer = EXCLUDED.answer, updated_at = now()",
    )
    .bind(couple_id)
    .bind(qid)
    .bind(user.id)
    .bind(answer.to_string())
    .execute(pool)
    .await
    ?;

    let answers = shared::answers_for_question(qid, couple_id).await?;
    Ok((StatusCode::OK, Json(json!({ "question": question, "answers": answers }))))
}
