use axum::{Json, extract::State};
use std::sync::Arc;

use crate::auth::AppState;
use crate::errors::AppResult;
use crate::models::{Role, SeedUsersResponse, UserResponse};
use crate::repositories::UserRepository;

pub const ADMIN_EMAIL: &str = "admin@example.com";
pub const JAMES_BOND_EMAIL: &str = "jamesbond@example.com";

#[utoipa::path(
    post,
    path = "/seed/users",
    responses((status = 201, description = "Seed users created", body = SeedUsersResponse)),
    tag = "seed"
)]
pub async fn seed_users(State(state): State<Arc<AppState>>) -> AppResult<(axum::http::StatusCode, Json<SeedUsersResponse>)> {
    let admin = UserRepository::upsert_seed_user(
        &state.pool,
        "Admin",
        ADMIN_EMAIL,
        &state.config.admin_password,
        Role::Admin,
    )
    .await?;

    let james = UserRepository::upsert_seed_user(
        &state.pool,
        "James Bond",
        JAMES_BOND_EMAIL,
        &state.config.staff_password,
        Role::Staff,
    )
    .await?;

    Ok((
        axum::http::StatusCode::CREATED,
        Json(SeedUsersResponse {
            admin: UserResponse::from(admin),
            james_bond: UserResponse::from(james),
        }),
    ))
}
