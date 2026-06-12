use axum::{Json, extract::State};
use std::sync::Arc;

use crate::auth::AppState;
use crate::errors::{AppError, AppResult};
use crate::models::{
    LoginChallengeResponse, LoginRequest, TokenResponse, Verify2faRequest,
};
use crate::repositories::{ChallengeRepository, EmailLogRepository, UserRepository};
use crate::security::{generate_verification_code, verify_password};

#[utoipa::path(
    post,
    path = "/auth/login",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "2FA challenge created", body = LoginChallengeResponse),
        (status = 401, description = "Invalid credentials"),
    ),
    tag = "auth"
)]
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<Json<LoginChallengeResponse>> {
    let user = UserRepository::find_by_email(&state.pool, &payload.email).await?;

    if !verify_password(&payload.password, &user.password_hash)? {
        return Err(AppError::Unauthorized("invalid email or password".into()));
    }

    let code = generate_verification_code();
    EmailLogRepository::log_verification_code(&state.pool, &user.email, &code).await?;
    let challenge_id = ChallengeRepository::create(&state.pool, user.id, &code).await?;

    Ok(Json(LoginChallengeResponse {
        login_challenge_id: challenge_id,
        message: "verification code sent (see /dev/email-logs/latest)".into(),
    }))
}

#[utoipa::path(
    post,
    path = "/auth/verify-2fa",
    request_body = Verify2faRequest,
    responses(
        (status = 200, description = "JWT issued", body = TokenResponse),
        (status = 401, description = "Invalid or expired code"),
    ),
    tag = "auth"
)]
pub async fn verify_2fa(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<Verify2faRequest>,
) -> AppResult<Json<TokenResponse>> {
    let user_id =
        ChallengeRepository::verify(&state.pool, payload.login_challenge_id, &payload.code).await?;
    let user = UserRepository::find_by_id(&state.pool, user_id).await?;
    let token = state.jwt.create_token(&user)?;

    Ok(Json(TokenResponse {
        token,
        token_type: "Bearer",
    }))
}
