use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::{Role, User};
use crate::security::hash_password;

pub struct UserRepository;

impl UserRepository {
    pub async fn upsert_seed_user(
        pool: &SqlitePool,
        full_name: &str,
        email: &str,
        password: &str,
        role: Role,
    ) -> AppResult<User> {
        let now = Utc::now();
        let password_hash = hash_password(password)?;
        let id = Uuid::new_v4();

        sqlx::query(
            r#"
            INSERT INTO users (id, full_name, email, password_hash, role, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(email) DO UPDATE SET
                full_name = excluded.full_name,
                password_hash = excluded.password_hash,
                role = excluded.role,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(id.to_string())
        .bind(full_name)
        .bind(email)
        .bind(password_hash)
        .bind(role.as_str())
        .bind(now.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(pool)
        .await
        .map_err(db_err)?;

        Self::find_by_email(pool, email).await
    }

    pub async fn find_by_email(pool: &SqlitePool, email: &str) -> AppResult<User> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, full_name, email, password_hash, role, created_at, updated_at FROM users WHERE email = ?1",
        )
        .bind(email.to_lowercase())
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| AppError::NotFound(format!("user {email} not found")))?;

        row.into_user()
    }

    pub async fn find_by_id(pool: &SqlitePool, id: Uuid) -> AppResult<User> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, full_name, email, password_hash, role, created_at, updated_at FROM users WHERE id = ?1",
        )
        .bind(id.to_string())
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| AppError::NotFound("user not found".into()))?;

        row.into_user()
    }
}

#[derive(sqlx::FromRow)]
struct UserRow {
    id: String,
    full_name: String,
    email: String,
    password_hash: String,
    role: String,
    created_at: String,
    updated_at: String,
}

impl UserRow {
    fn into_user(self) -> AppResult<User> {
        let role = parse_role(&self.role)?;
        Ok(User {
            id: Uuid::parse_str(&self.id).map_err(|e| AppError::Internal(e.to_string()))?,
            full_name: self.full_name,
            email: self.email,
            password_hash: self.password_hash,
            role,
            created_at: chrono::DateTime::parse_from_rfc3339(&self.created_at)
                .map_err(|e| AppError::Internal(e.to_string()))?
                .with_timezone(&Utc),
            updated_at: chrono::DateTime::parse_from_rfc3339(&self.updated_at)
                .map_err(|e| AppError::Internal(e.to_string()))?
                .with_timezone(&Utc),
        })
    }
}

fn parse_role(value: &str) -> AppResult<Role> {
    match value {
        "admin" => Ok(Role::Admin),
        "staff" => Ok(Role::Staff),
        _ => Err(AppError::Internal(format!("unknown role: {value}"))),
    }
}

fn db_err(e: sqlx::Error) -> AppError {
    AppError::Internal(format!("database error: {e}"))
}
