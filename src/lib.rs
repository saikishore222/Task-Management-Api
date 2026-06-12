pub mod auth;
pub mod cache;
pub mod config;
pub mod db;
pub mod errors;
pub mod handlers;
pub mod models;
pub mod openapi;
pub mod repositories;
pub mod routes;
pub mod security;

use std::sync::Arc;

use auth::{AppState, JwtService};
use axum::Router;
use cache::TaskViewCache;
use config::Config;
use errors::AppResult;

pub async fn build_app(config: Config) -> AppResult<Router> {
    let pool = db::connect(&config.database_url).await?;
    let state = Arc::new(AppState {
        jwt: JwtService::new(&config),
        pool,
        cache: Arc::new(TaskViewCache::default()),
        config: config.clone(),
    });
    Ok(routes::create_router(state))
}
