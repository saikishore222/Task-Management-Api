use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::{CreateTaskRequest, Task, TaskListItem, TaskPriority, TaskStatus};

pub struct TaskRepository;

impl TaskRepository {
    pub async fn create(
        pool: &SqlitePool,
        request: CreateTaskRequest,
        created_by_id: Uuid,
    ) -> AppResult<Task> {
        if request.title.trim().is_empty() {
            return Err(AppError::BadRequest("title is required".into()));
        }

        let now = Utc::now();
        let id = Uuid::new_v4();
        let priority = request.priority.unwrap_or(TaskPriority::Medium);

        sqlx::query(
            r#"
            INSERT INTO tasks (id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at)
            VALUES (?1, ?2, ?3, 'todo', ?4, ?5, NULL, ?6, ?7)
            "#,
        )
        .bind(id.to_string())
        .bind(request.title)
        .bind(request.description)
        .bind(priority.as_str())
        .bind(created_by_id.to_string())
        .bind(now.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(pool)
        .await
        .map_err(db_err)?;

        Self::find_by_id(pool, id).await
    }

    pub async fn assign_many(
        pool: &SqlitePool,
        task_ids: &[Uuid],
        assignee_id: Uuid,
    ) -> AppResult<Vec<Task>> {
        if task_ids.is_empty() {
            return Err(AppError::BadRequest("task_ids cannot be empty".into()));
        }

        let now = Utc::now().to_rfc3339();
        let mut assigned = Vec::new();

        for task_id in task_ids {
            let rows = sqlx::query(
                "UPDATE tasks SET assigned_to_id = ?1, updated_at = ?2 WHERE id = ?3",
            )
            .bind(assignee_id.to_string())
            .bind(&now)
            .bind(task_id.to_string())
            .execute(pool)
            .await
            .map_err(db_err)?;

            if rows.rows_affected() == 0 {
                return Err(AppError::NotFound(format!("task {task_id} not found")));
            }

            assigned.push(Self::find_by_id(pool, *task_id).await?);
        }

        Ok(assigned)
    }

    pub async fn list_assigned_to(pool: &SqlitePool, assignee_id: Uuid) -> AppResult<Vec<TaskListItem>> {
        let rows = sqlx::query_as::<_, AssignedTaskRow>(
            r#"
            SELECT t.id, t.title, t.status, t.priority, u.email as assignee_email
            FROM tasks t
            JOIN users u ON u.id = t.assigned_to_id
            WHERE t.assigned_to_id = ?1
            ORDER BY t.created_at ASC
            "#,
        )
        .bind(assignee_id.to_string())
        .fetch_all(pool)
        .await
        .map_err(db_err)?;

        rows.into_iter().map(|row| row.into_item()).collect()
    }

    async fn find_by_id(pool: &SqlitePool, id: Uuid) -> AppResult<Task> {
        let row = sqlx::query_as::<_, TaskRow>(
            r#"
            SELECT id, title, description, status, priority, created_by_id, assigned_to_id, created_at, updated_at
            FROM tasks WHERE id = ?1
            "#,
        )
        .bind(id.to_string())
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| AppError::NotFound("task not found".into()))?;

        row.into_task()
    }
}

#[derive(sqlx::FromRow)]
struct TaskRow {
    id: String,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    created_by_id: String,
    assigned_to_id: Option<String>,
    created_at: String,
    updated_at: String,
}

impl TaskRow {
    fn into_task(self) -> AppResult<Task> {
        Ok(Task {
            id: parse_uuid(&self.id)?,
            title: self.title,
            description: self.description,
            status: parse_status(&self.status)?,
            priority: parse_priority(&self.priority)?,
            created_by_id: parse_uuid(&self.created_by_id)?,
            assigned_to_id: self.assigned_to_id.map(|id| parse_uuid(&id)).transpose()?,
            created_at: parse_dt(&self.created_at)?,
            updated_at: parse_dt(&self.updated_at)?,
        })
    }
}

#[derive(sqlx::FromRow)]
struct AssignedTaskRow {
    id: String,
    title: String,
    status: String,
    priority: String,
    assignee_email: String,
}

impl AssignedTaskRow {
    fn into_item(self) -> AppResult<TaskListItem> {
        Ok(TaskListItem {
            id: parse_uuid(&self.id)?,
            title: self.title,
            status: parse_status(&self.status)?,
            priority: parse_priority(&self.priority)?,
            assigned_to: self.assignee_email,
        })
    }
}

impl TaskPriority {
    fn as_str(self) -> &'static str {
        match self {
            TaskPriority::Low => "low",
            TaskPriority::Medium => "medium",
            TaskPriority::High => "high",
        }
    }
}

fn parse_uuid(value: &str) -> AppResult<Uuid> {
    Uuid::parse_str(value).map_err(|e| AppError::Internal(e.to_string()))
}

fn parse_dt(value: &str) -> AppResult<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| AppError::Internal(e.to_string()))
}

fn parse_status(value: &str) -> AppResult<TaskStatus> {
    match value {
        "todo" => Ok(TaskStatus::Todo),
        "in_progress" => Ok(TaskStatus::InProgress),
        "done" => Ok(TaskStatus::Done),
        _ => Err(AppError::Internal(format!("unknown status: {value}"))),
    }
}

fn parse_priority(value: &str) -> AppResult<TaskPriority> {
    match value {
        "low" => Ok(TaskPriority::Low),
        "medium" => Ok(TaskPriority::Medium),
        "high" => Ok(TaskPriority::High),
        _ => Err(AppError::Internal(format!("unknown priority: {value}"))),
    }
}

fn db_err(e: sqlx::Error) -> AppError {
    AppError::Internal(format!("database error: {e}"))
}
