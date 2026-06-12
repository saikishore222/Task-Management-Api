use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::EmailLogResponse;

pub struct EmailLogRepository;

impl EmailLogRepository {
    pub async fn log_verification_code(
        pool: &SqlitePool,
        recipient_email: &str,
        verification_code: &str,
    ) -> AppResult<()> {
        let id = Uuid::new_v4();
        let sent_at = Utc::now().to_rfc3339();

        sqlx::query(
            "INSERT INTO email_logs (id, recipient_email, verification_code, sent_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(id.to_string())
        .bind(recipient_email)
        .bind(verification_code)
        .bind(sent_at)
        .execute(pool)
        .await
        .map_err(db_err)?;

        tracing::info!(
            target: "dev_email",
            to = %recipient_email,
            code = %verification_code,
            "2FA verification email"
        );
        println!("[DEV EMAIL] To: {recipient_email} | Code: {verification_code}");

        Ok(())
    }

    pub async fn latest(pool: &SqlitePool) -> AppResult<EmailLogResponse> {
        let row = sqlx::query_as::<_, EmailLogRow>(
            "SELECT recipient_email, verification_code, sent_at FROM email_logs ORDER BY sent_at DESC LIMIT 1",
        )
        .fetch_optional(pool)
        .await
        .map_err(db_err)?
        .ok_or_else(|| AppError::NotFound("no email logs yet".into()))?;

        Ok(EmailLogResponse {
            recipient_email: row.recipient_email,
            verification_code: row.verification_code,
            sent_at: chrono::DateTime::parse_from_rfc3339(&row.sent_at)
                .map_err(|e| AppError::Internal(e.to_string()))?
                .with_timezone(&Utc),
        })
    }
}

#[derive(sqlx::FromRow)]
struct EmailLogRow {
    recipient_email: String,
    verification_code: String,
    sent_at: String,
}

fn db_err(e: sqlx::Error) -> AppError {
    AppError::Internal(format!("database error: {e}"))
}
