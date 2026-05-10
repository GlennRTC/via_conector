use crate::DbError;

/// Type alias for the PostgreSQL connection pool used throughout the platform.
pub type DbPool = sqlx::PgPool;

/// Creates a new connection pool from a `DATABASE_URL`-style connection string.
pub async fn connect(database_url: &str) -> Result<DbPool, DbError> {
    sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await
        .map_err(DbError::Sqlx)
}
