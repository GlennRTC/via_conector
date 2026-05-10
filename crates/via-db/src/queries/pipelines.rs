use crate::{models::Pipeline, DbError, DbPool};
use uuid::Uuid;

pub async fn list(pool: &DbPool) -> Result<Vec<Pipeline>, DbError> {
    sqlx::query_as::<_, Pipeline>("SELECT * FROM pipelines ORDER BY created_at DESC")
        .fetch_all(pool)
        .await
        .map_err(DbError::Sqlx)
}

pub async fn get(pool: &DbPool, id: Uuid) -> Result<Option<Pipeline>, DbError> {
    sqlx::query_as::<_, Pipeline>("SELECT * FROM pipelines WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(DbError::Sqlx)
}

pub async fn create(
    pool: &DbPool,
    name: &str,
    description: Option<&str>,
    created_by: Option<Uuid>,
) -> Result<Pipeline, DbError> {
    sqlx::query_as::<_, Pipeline>(
        "INSERT INTO pipelines (name, description, created_by)
         VALUES ($1, $2, $3)
         RETURNING *",
    )
    .bind(name)
    .bind(description)
    .bind(created_by)
    .fetch_one(pool)
    .await
    .map_err(DbError::Sqlx)
}

pub async fn update(
    pool: &DbPool,
    id: Uuid,
    name: Option<&str>,
    description: Option<Option<&str>>,
    canvas_state: Option<serde_json::Value>,
) -> Result<Pipeline, DbError> {
    sqlx::query_as::<_, Pipeline>(
        "UPDATE pipelines
         SET name         = COALESCE($2, name),
             description  = CASE WHEN $3 THEN $4 ELSE description END,
             canvas_state = COALESCE($5, canvas_state),
             updated_at   = now()
         WHERE id = $1
         RETURNING *",
    )
    .bind(id)
    .bind(name)
    .bind(description.is_some())
    .bind(description.flatten())
    .bind(canvas_state)
    .fetch_optional(pool)
    .await
    .map_err(DbError::Sqlx)?
    .ok_or(DbError::NotFound)
}

pub async fn update_canvas(
    pool: &DbPool,
    id: Uuid,
    canvas_state: serde_json::Value,
) -> Result<Pipeline, DbError> {
    sqlx::query_as::<_, Pipeline>(
        "UPDATE pipelines
         SET canvas_state = $2, updated_at = now()
         WHERE id = $1
         RETURNING *",
    )
    .bind(id)
    .bind(canvas_state)
    .fetch_optional(pool)
    .await
    .map_err(DbError::Sqlx)?
    .ok_or(DbError::NotFound)
}

pub async fn update_status(pool: &DbPool, id: Uuid, status: &str) -> Result<Pipeline, DbError> {
    sqlx::query_as::<_, Pipeline>(
        "UPDATE pipelines
         SET status = $2, updated_at = now()
         WHERE id = $1
         RETURNING *",
    )
    .bind(id)
    .bind(status)
    .fetch_optional(pool)
    .await
    .map_err(DbError::Sqlx)?
    .ok_or(DbError::NotFound)
}

pub async fn delete(pool: &DbPool, id: Uuid) -> Result<(), DbError> {
    let result = sqlx::query("DELETE FROM pipelines WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .map_err(DbError::Sqlx)?;

    if result.rows_affected() == 0 {
        return Err(DbError::NotFound);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    async fn test_pool() -> DbPool {
        crate::connect(
            &std::env::var("DATABASE_URL").expect("DATABASE_URL required"),
        )
        .await
        .expect("failed to connect")
    }

    #[tokio::test]
    #[ignore]
    async fn create_and_list_pipeline() {
        let pool = test_pool().await;
        let name = format!("Test Pipeline {}", uuid::Uuid::new_v4());
        let pipeline = create(&pool, &name, Some("integration test"), None).await.unwrap();

        assert_eq!(pipeline.name, name);
        assert_eq!(pipeline.status, "draft");

        let all = list(&pool).await.unwrap();
        assert!(all.iter().any(|p| p.id == pipeline.id));

        delete(&pool, pipeline.id).await.unwrap();
    }

    #[tokio::test]
    #[ignore]
    async fn update_canvas_roundtrip() {
        let pool = test_pool().await;
        let pipeline = create(&pool, "canvas test", None, None).await.unwrap();

        let state = json!({ "nodes": [{ "id": "n1" }], "edges": [] });
        let updated = update_canvas(&pool, pipeline.id, state.clone()).await.unwrap();
        assert_eq!(updated.canvas_state, state);

        delete(&pool, pipeline.id).await.unwrap();
    }

    #[tokio::test]
    #[ignore]
    async fn delete_pipeline_returns_not_found_on_missing() {
        let pool = test_pool().await;
        let result = delete(&pool, uuid::Uuid::new_v4()).await;
        assert!(matches!(result, Err(DbError::NotFound)));
    }
}
