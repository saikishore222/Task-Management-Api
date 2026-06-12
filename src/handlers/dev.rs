use axum::{Json, extract::State};
use std::sync::Arc;

use crate::auth::AppState;
use crate::errors::AppResult;
use crate::models::EmailLogResponse;
use crate::repositories::EmailLogRepository;

#[utoipa::path(
    get,
    path = "/dev/email-logs/latest",
    responses((status = 200, description = "Latest dev email", body = EmailLogResponse)),
    tag = "dev"
)]
pub async fn latest_email_log(
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<EmailLogResponse>> {
    let log = EmailLogRepository::latest(&state.pool).await?;
    Ok(Json(log))
}
