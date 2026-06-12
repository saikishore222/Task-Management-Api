use chrono::{Duration, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::security::{hash_verification_code, verify_verification_code};

pub struct ChallengeRepository;

impl ChallengeRepository {
    pub async fn create(pool: &SqlitePool, user_id: Uuid, code: &str) -> AppResult<Uuid> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let expires_at = now + Duration::minutes(5);

        sqlx::query(
            r#"
            INSERT INTO login_challenges (id, user_id, code_hash, expires_at, used_at, created_at)
            VALUES (?1, ?2, ?3, ?4, NULL, ?5)
            "#,
        )
        .bind(id.to_string())
        .bind(user_id.to_string())
        .bind(hash_verification_code(code))
        .bind(expires_at.to_rfc3339())
        .bind(now.to_rfc3339())
        .execute(pool)
        .await
        .map_err(db_err)?;

        Ok(id)
    }

    pub async fn verify(pool: &SqlitePool, challenge_id: Uuid, code: &str) -> AppResult<Uuid> {
        let row = sqlx::query_as::<_, ChallengeRow>(
            r#"
            SELECT id, user_id, code_hash, expires_at, used_at
            FROM login_challenges WHERE id = ?1
            "#,
        )
        .bind(challenge_id.to_string())
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| AppError::Unauthorized("invalid login challenge".into()))?;

        if row.used_at.is_some() {
            return Err(AppError::Unauthorized("verification code already used".into()));
        }

        let expires_at = chrono::DateTime::parse_from_rfc3339(&row.expires_at)
            .map_err(|e| AppError::Internal(e.to_string()))?
            .with_timezone(&Utc);

        if Utc::now() > expires_at {
            return Err(AppError::Unauthorized("verification code expired".into()));
        }

        if !verify_verification_code(code, &row.code_hash) {
            return Err(AppError::Unauthorized("invalid verification code".into()));
        }

        let now = Utc::now().to_rfc3339();
        sqlx::query("UPDATE login_challenges SET used_at = ?1 WHERE id = ?2")
            .bind(&now)
            .bind(challenge_id.to_string())
            .execute(pool)
            .await
            .map_err(db_err)?;

        Uuid::parse_str(&row.user_id).map_err(|e| AppError::Internal(e.to_string()))
    }
}

#[derive(sqlx::FromRow)]
struct ChallengeRow {
    id: String,
    user_id: String,
    code_hash: String,
    expires_at: String,
    used_at: Option<String>,
}

fn db_err(e: sqlx::Error) -> AppError {
    AppError::Internal(format!("database error: {e}"))
}
