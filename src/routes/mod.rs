use axum::{
    Router,
    routing::{get, post},
};
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::auth::AppState;
use crate::handlers::{
    assign_tasks, create_task, latest_email_log, login, seed_users, verify_2fa, view_my_tasks,
};
use crate::openapi::ApiDoc;

pub fn create_router(state: Arc<AppState>) -> Router {
    let api = Router::new()
        .route("/seed/users", post(seed_users))
        .route("/auth/login", post(login))
        .route("/auth/verify-2fa", post(verify_2fa))
        .route("/dev/email-logs/latest", get(latest_email_log))
        .route("/tasks", post(create_task))
        .route("/tasks/assign", post(assign_tasks))
        .route("/tasks/view-my-tasks", get(view_my_tasks))
        .with_state(state);

    Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .merge(api)
}
