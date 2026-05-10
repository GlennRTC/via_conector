use crate::{models::RefreshToken, DbError, DbPool};
use chrono::{DateTime, Utc};
use uuid::Uuid;

pub async fn create(
    pool: &DbPool,
    user_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
) -> Result<RefreshToken, DbError> {
    sqlx::query_as::<_, RefreshToken>(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at)
         VALUES ($1, $2, $3)
         RETURNING *",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .fetch_one(pool)
    .await
    .map_err(DbError::Sqlx)
}

pub async fn find_by_hash(pool: &DbPool, hash: &str) -> Result<Option<RefreshToken>, DbError> {
    sqlx::query_as::<_, RefreshToken>(
        "SELECT * FROM refresh_tokens WHERE token_hash = $1 AND expires_at > now()",
    )
    .bind(hash)
    .fetch_optional(pool)
    .await
    .map_err(DbError::Sqlx)
}

pub async fn delete(pool: &DbPool, id: Uuid) -> Result<(), DbError> {
    sqlx::query("DELETE FROM refresh_tokens WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?;
    Ok(())
}

pub async fn delete_expired(pool: &DbPool) -> Result<u64, DbError> {
    let result = sqlx::query("DELETE FROM refresh_tokens WHERE expires_at <= now()")
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?;
    Ok(result.rows_affected())
}
