use utoipa::OpenApi;

use crate::models::{
    AssignTasksRequest, CacheMeta, CreateTaskRequest, EmailLogResponse, LoginChallengeResponse,
    LoginRequest, Role, SeedUsersResponse, TaskListItem, TaskPriority, TaskResponse, TaskStatus,
    TaskSummary, TokenResponse, UserResponse, UserSummary, Verify2faRequest, ViewMyTasksResponse,
};

#[derive(OpenApi)]
#[openapi(
    paths(
        crate::handlers::seed::seed_users,
        crate::handlers::auth::login,
        crate::handlers::auth::verify_2fa,
        crate::handlers::dev::latest_email_log,
        crate::handlers::tasks::create_task,
        crate::handlers::tasks::assign_tasks,
        crate::handlers::tasks::view_my_tasks,
    ),
    components(schemas(
        SeedUsersResponse,
        UserResponse,
        LoginRequest,
        LoginChallengeResponse,
        Verify2faRequest,
        TokenResponse,
        EmailLogResponse,
        CreateTaskRequest,
        AssignTasksRequest,
        TaskResponse,
        ViewMyTasksResponse,
        TaskListItem,
        TaskSummary,
        UserSummary,
        CacheMeta,
        Role,
        TaskStatus,
        TaskPriority,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "seed", description = "Seed data"),
        (name = "auth", description = "Authentication"),
        (name = "dev", description = "Development helpers"),
        (name = "tasks", description = "Tasks"),
    ),
    info(
        title = "Task Management API",
        version = "0.1.0",
        description = "Assignment API with 2FA, RBAC, SQLite, and in-memory caching."
    )
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::HttpBuilder::new()
                        .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
