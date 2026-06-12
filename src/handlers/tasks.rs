use axum::{Json, extract::State};
use std::sync::Arc;

use crate::auth::{AdminUser, AppState, AuthUser};
use crate::errors::{AppError, AppResult};
use crate::models::{
    AssignTasksRequest, CacheMeta, CreateTaskRequest, Role, TaskResponse, TaskSummary,
    UserSummary, ViewMyTasksResponse,
};
use crate::repositories::{TaskRepository, UserRepository};

#[utoipa::path(
    post,
    path = "/tasks",
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Task created", body = TaskResponse),
        (status = 403, description = "Admin only"),
    ),
    security(("bearer_auth" = [])),
    tag = "tasks"
)]
pub async fn create_task(
    AuthUser(claims): AuthUser,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTaskRequest>,
) -> AppResult<(axum::http::StatusCode, Json<TaskResponse>)> {
    if claims.role != Role::Admin {
        return Err(AppError::Forbidden("only admins can create tasks".into()));
    }

    let task = TaskRepository::create(&state.pool, payload, claims.sub).await?;
    Ok((axum::http::StatusCode::CREATED, Json(task.into())))
}

#[utoipa::path(
    post,
    path = "/tasks/assign",
    request_body = AssignTasksRequest,
    responses((status = 200, description = "Tasks assigned")),
    security(("bearer_auth" = [])),
    tag = "tasks"
)]
pub async fn assign_tasks(
    AdminUser(_claims): AdminUser,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<AssignTasksRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let assignee = UserRepository::find_by_email(&state.pool, &payload.assignee_email).await?;
    TaskRepository::assign_many(&state.pool, &payload.task_ids, assignee.id).await?;
    state.cache.invalidate(assignee.id);

    Ok(Json(serde_json::json!({
        "assigned_count": payload.task_ids.len(),
        "assignee_email": assignee.email,
    })))
}

#[utoipa::path(
    get,
    path = "/tasks/view-my-tasks",
    responses((status = 200, description = "Assigned tasks", body = ViewMyTasksResponse)),
    security(("bearer_auth" = [])),
    tag = "tasks"
)]
pub async fn view_my_tasks(
    AuthUser(claims): AuthUser,
    State(state): State<Arc<AppState>>,
) -> AppResult<Json<ViewMyTasksResponse>> {
    if let Some(mut cached) = state.cache.get(claims.sub) {
        cached.cache.hit = true;
        return Ok(Json(cached));
    }

    let user = UserRepository::find_by_id(&state.pool, claims.sub).await?;
    let tasks = TaskRepository::list_assigned_to(&state.pool, claims.sub).await?;
    let total = tasks.len();

    let response = ViewMyTasksResponse {
        user: UserSummary {
            email: user.email,
            role: user.role,
        },
        tasks,
        summary: TaskSummary {
            total_assigned_tasks: total,
        },
        cache: CacheMeta { hit: false },
    };

    state.cache.set(claims.sub, response.clone());
    Ok(Json(response))
}
