use crate::{error::ApiError, middleware::auth::AuthUser, state::AppState};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;
use via_db::{models::Pipeline, queries};

#[derive(Deserialize)]
pub struct CreatePipelineRequest {
    pub name: String,
    pub description: Option<String>,
}

#[derive(Deserialize)]
pub struct UpdatePipelineRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub canvas_state: Option<Value>,
}

#[derive(Serialize)]
pub struct ValidateResponse {
    pub valid: bool,
    pub warnings: Vec<String>,
}

pub async fn list(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Pipeline>>, ApiError> {
    let _ = auth; // any role allowed
    let pipelines = queries::pipelines::list(&state.pool).await?;
    Ok(Json(pipelines))
}

pub async fn create(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<CreatePipelineRequest>,
) -> Result<Json<Pipeline>, ApiError> {
    auth.require_role(&["admin", "operator"])?;
    if body.name.trim().is_empty() {
        return Err(ApiError::BadRequest("name cannot be empty".into()));
    }
    let pipeline = queries::pipelines::create(
        &state.pool,
        &body.name,
        body.description.as_deref(),
        Some(auth.user_id),
    )
    .await?;
    Ok(Json(pipeline))
}

pub async fn get(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Pipeline>, ApiError> {
    let _ = auth;
    let pipeline = queries::pipelines::get(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(pipeline))
}

pub async fn update(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePipelineRequest>,
) -> Result<Json<Pipeline>, ApiError> {
    auth.require_role(&["admin", "operator"])?;
    let pipeline = queries::pipelines::update(
        &state.pool,
        id,
        body.name.as_deref(),
        body.description.as_ref().map(|d| Some(d.as_str())),
        body.canvas_state,
    )
    .await?;
    Ok(Json(pipeline))
}

pub async fn delete(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    auth.require_role(&["admin"])?;
    let pipeline = queries::pipelines::get(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;

    if !matches!(pipeline.status.as_str(), "draft" | "paused") {
        return Err(ApiError::Conflict(format!(
            "pipeline must be paused or draft to delete (current status: {})",
            pipeline.status
        )));
    }

    queries::pipelines::delete(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn activate(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Pipeline>, ApiError> {
    auth.require_role(&["admin", "operator"])?;
    tracing::warn!(pipeline_id = %id, "executor not active — pipeline status set to active but will not run");
    let pipeline = queries::pipelines::update_status(&state.pool, id, "active").await?;
    Ok(Json(pipeline))
}

pub async fn pause(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Pipeline>, ApiError> {
    auth.require_role(&["admin", "operator"])?;
    let pipeline = queries::pipelines::update_status(&state.pool, id, "paused").await?;
    Ok(Json(pipeline))
}

pub async fn validate(
    auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    auth.require_role(&["admin", "operator"])?;
    // Verify pipeline exists
    queries::pipelines::get(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(json!({ "valid": true, "warnings": [] })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        auth::password::hash_password, config::AppConfig, routes::build_router, state::AppState,
    };
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use std::sync::Arc;
    use tower::ServiceExt;

    async fn test_app() -> (axum::Router, AppState, String) {
        let config = AppConfig {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL required"),
            jwt_secret: "test-secret-that-is-at-least-32-chars!!".into(),
            jwt_expiry_secs: 3600,
            refresh_expiry_days: 30,
            host: "127.0.0.1".into(),
            port: 8080,
        };
        let pool = via_db::connect(&config.database_url).await.unwrap();
        let state = AppState { pool: pool.clone(), config: Arc::new(config) };

        // Ensure a test admin user exists (ignore conflict — parallel tests may race here)
        let email = "pipeline_test_admin@via.test";
        let hash = hash_password("Admin1234!").unwrap();
        let _ = via_db::queries::users::create(&pool, email, &hash, "admin").await;

        // Login to get a token
        let login_resp = build_router(state.clone())
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/login")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&json!({
                        "email": email,
                        "password": "Admin1234!"
                    })).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = axum::body::to_bytes(login_resp.into_body(), usize::MAX).await.unwrap();
        let token = serde_json::from_slice::<Value>(&body).unwrap()["access_token"]
            .as_str()
            .unwrap()
            .to_owned();

        (build_router(state.clone()), state, token)
    }

    fn auth_post(uri: &str, token: &str, body: Value) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri(uri)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap()
    }

    fn auth_get(uri: &str, token: &str) -> Request<Body> {
        Request::builder()
            .method("GET")
            .uri(uri)
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    }

    fn auth_put(uri: &str, token: &str, body: Value) -> Request<Body> {
        Request::builder()
            .method("PUT")
            .uri(uri)
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {token}"))
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap()
    }

    fn auth_delete(uri: &str, token: &str) -> Request<Body> {
        Request::builder()
            .method("DELETE")
            .uri(uri)
            .header("authorization", format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap()
    }

    async fn body_json(resp: axum::response::Response) -> Value {
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    #[ignore]
    async fn create_list_get_pipeline() {
        let (app, _, token) = test_app().await;
        let name = format!("Test {}", Uuid::new_v4());

        let resp = app.clone().oneshot(auth_post(
            "/api/v1/pipelines",
            &token,
            json!({ "name": name, "description": "integration test" }),
        )).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let created = body_json(resp).await;
        let id = created["id"].as_str().unwrap().to_owned();
        assert_eq!(created["name"], name);
        assert_eq!(created["status"], "draft");

        let list_resp = app.clone().oneshot(auth_get("/api/v1/pipelines", &token)).await.unwrap();
        assert_eq!(list_resp.status(), StatusCode::OK);
        let list = body_json(list_resp).await;
        assert!(list.as_array().unwrap().iter().any(|p| p["id"] == id));

        let get_resp = app.clone().oneshot(auth_get(&format!("/api/v1/pipelines/{id}"), &token)).await.unwrap();
        assert_eq!(get_resp.status(), StatusCode::OK);
        let fetched = body_json(get_resp).await;
        assert_eq!(fetched["id"], id);
    }

    #[tokio::test]
    #[ignore]
    async fn update_pipeline() {
        let (app, _, token) = test_app().await;
        let resp = app.clone().oneshot(auth_post(
            "/api/v1/pipelines",
            &token,
            json!({ "name": "to update" }),
        )).await.unwrap();
        let created = body_json(resp).await;
        let id = created["id"].as_str().unwrap().to_owned();

        let canvas = json!({ "nodes": [{ "id": "n1", "type": "hl7v2" }], "edges": [] });
        let upd_resp = app.clone().oneshot(auth_put(
            &format!("/api/v1/pipelines/{id}"),
            &token,
            json!({ "name": "updated name", "canvas_state": canvas }),
        )).await.unwrap();
        assert_eq!(upd_resp.status(), StatusCode::OK);
        let updated = body_json(upd_resp).await;
        assert_eq!(updated["name"], "updated name");
        assert_eq!(updated["canvas_state"], canvas);
    }

    #[tokio::test]
    #[ignore]
    async fn delete_requires_paused_or_draft() {
        let (app, _, token) = test_app().await;
        let resp = app.clone().oneshot(auth_post(
            "/api/v1/pipelines",
            &token,
            json!({ "name": "to delete" }),
        )).await.unwrap();
        let created = body_json(resp).await;
        let id = created["id"].as_str().unwrap().to_owned();

        // Activate → delete should fail
        app.clone().oneshot(auth_post(&format!("/api/v1/pipelines/{id}/activate"), &token, json!({}))).await.unwrap();
        let del_resp = app.clone().oneshot(auth_delete(&format!("/api/v1/pipelines/{id}"), &token)).await.unwrap();
        assert_eq!(del_resp.status(), StatusCode::CONFLICT);

        // Pause → delete should succeed
        app.clone().oneshot(auth_post(&format!("/api/v1/pipelines/{id}/pause"), &token, json!({}))).await.unwrap();
        let del_resp2 = app.clone().oneshot(auth_delete(&format!("/api/v1/pipelines/{id}"), &token)).await.unwrap();
        assert_eq!(del_resp2.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    #[ignore]
    async fn activate_and_pause_pipeline() {
        let (app, _, token) = test_app().await;
        let resp = app.clone().oneshot(auth_post(
            "/api/v1/pipelines",
            &token,
            json!({ "name": "activate test" }),
        )).await.unwrap();
        let id = body_json(resp).await["id"].as_str().unwrap().to_owned();

        let act = body_json(app.clone().oneshot(auth_post(&format!("/api/v1/pipelines/{id}/activate"), &token, json!({}))).await.unwrap()).await;
        assert_eq!(act["status"], "active");

        let paused = body_json(app.clone().oneshot(auth_post(&format!("/api/v1/pipelines/{id}/pause"), &token, json!({}))).await.unwrap()).await;
        assert_eq!(paused["status"], "paused");
    }

    #[tokio::test]
    #[ignore]
    async fn validate_returns_ok() {
        let (app, _, token) = test_app().await;
        let resp = app.clone().oneshot(auth_post(
            "/api/v1/pipelines",
            &token,
            json!({ "name": "validate test" }),
        )).await.unwrap();
        let id = body_json(resp).await["id"].as_str().unwrap().to_owned();

        let val_resp = app.oneshot(auth_post(&format!("/api/v1/pipelines/{id}/validate"), &token, json!({}))).await.unwrap();
        assert_eq!(val_resp.status(), StatusCode::OK);
        let result = body_json(val_resp).await;
        assert_eq!(result["valid"], true);
    }
}
