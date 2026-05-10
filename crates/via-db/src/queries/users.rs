use crate::{models::User, DbError, DbPool};
use uuid::Uuid;

pub async fn find_by_email(pool: &DbPool, email: &str) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(DbError::Sqlx)
}

pub async fn create(
    pool: &DbPool,
    email: &str,
    password_hash: &str,
    role: &str,
) -> Result<User, DbError> {
    sqlx::query_as::<_, User>(
        "INSERT INTO users (email, password_hash, role)
         VALUES ($1, $2, $3)
         RETURNING *",
    )
    .bind(email)
    .bind(password_hash)
    .bind(role)
    .fetch_one(pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.constraint() == Some("users_email_key") => {
            DbError::Conflict(format!("email '{email}' already exists"))
        }
        _ => DbError::Sqlx(e),
    })
}

pub async fn get(pool: &DbPool, id: Uuid) -> Result<Option<User>, DbError> {
    sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(DbError::Sqlx)
}

pub async fn count(pool: &DbPool) -> Result<i64, DbError> {
    let row: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await
        .map_err(DbError::Sqlx)?;
    Ok(row.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore]
    async fn create_and_find_user() {
        let pool = crate::connect(
            &std::env::var("DATABASE_URL").expect("DATABASE_URL required"),
        )
        .await
        .unwrap();

        let email = format!("test_{}@via.test", uuid::Uuid::new_v4());
        let user = create(&pool, &email, "hashed_pw", "operator").await.unwrap();

        assert_eq!(user.email, email);
        assert_eq!(user.role, "operator");

        let found = find_by_email(&pool, &email).await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, user.id);
    }

    #[tokio::test]
    #[ignore]
    async fn find_by_email_returns_none_for_unknown() {
        let pool = crate::connect(
            &std::env::var("DATABASE_URL").expect("DATABASE_URL required"),
        )
        .await
        .unwrap();

        let result = find_by_email(&pool, "nobody@via.test").await.unwrap();
        assert!(result.is_none());
    }
}
