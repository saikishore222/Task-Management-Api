use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use std::sync::Arc;

use crate::cache::TaskViewCache;
use crate::config::Config;
use crate::db::DbPool;
use crate::errors::AppError;
use crate::models::{Claims, Role};
use super::jwt::JwtService;

pub struct AuthUser(pub Claims);

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        Ok(AuthUser(extract_bearer_claims(parts, state)?))
    }
}

pub struct AdminUser(pub Claims);

impl FromRequestParts<Arc<AppState>> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let claims = extract_bearer_claims(parts, state)?;
        if claims.role != Role::Admin {
            return Err(AppError::Forbidden("admin role required".into()));
        }
        Ok(AdminUser(claims))
    }
}

fn extract_bearer_claims(parts: &Parts, state: &Arc<AppState>) -> Result<Claims, AppError> {
    let auth_header = parts
        .headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("missing authorization header".into()))?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("invalid authorization scheme".into()))?;

    state.jwt.verify_token(token)
}

pub struct AppState {
    pub pool: DbPool,
    pub jwt: JwtService,
    pub cache: Arc<TaskViewCache>,
    pub config: Config,
}
