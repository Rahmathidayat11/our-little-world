//! Dashboard — setara `server-python/app/api/dashboard.py`.

use axum::routing::get;
use axum::{Extension, Json, Router};
use serde_json::Value;

use crate::api::shared;
use crate::error::ApiResult;
use crate::jwt::{couple_of, CurrentUser};
use crate::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(get_dashboard))
}

async fn get_dashboard(
    Extension(user): Extension<CurrentUser>,
) -> ApiResult<Json<Value>> {
    let couple_id = couple_of(&user)?;
    let data = shared::fetch_dashboard_json(couple_id).await?;
    Ok(Json(data))
}
