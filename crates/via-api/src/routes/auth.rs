use crate::{
    auth::{
        jwt::encode_token,
        password::verify_password,
    },
    error::ApiError,
    state::AppState,
};
use axum::{extract::State, Json};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use via_db::queries;

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub user: UserInfo,
}

#[derive(Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub email: String,
    pub role: String,
}

#[derive(Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let user = queries::users::find_by_email(&state.pool, &body.email)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    if !verify_password(&body.password, &user.password_hash)? {
        return Err(ApiError::Unauthorized);
    }

    issue_tokens(&state, user.id, &user.email, &user.role).await
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let hash = token_hash(&body.refresh_token);
    let record = queries::refresh_tokens::find_by_hash(&state.pool, &hash)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    let user = queries::users::get(&state.pool, record.user_id)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    // Rotate: delete old token before issuing new one
    queries::refresh_tokens::delete(&state.pool, record.id).await?;

    issue_tokens(&state, user.id, &user.email, &user.role).await
}

pub(crate) async fn issue_tokens(
    state: &AppState,
    user_id: Uuid,
    email: &str,
    role: &str,
) -> Result<Json<AuthResponse>, ApiError> {
    let access_token = encode_token(user_id, role, &state.config.jwt_secret, state.config.jwt_expiry_secs)?;

    let raw_refresh = Uuid::new_v4().to_string();
    let hash = token_hash(&raw_refresh);
    let expires_at = Utc::now() + chrono::Duration::days(state.config.refresh_expiry_days);
    queries::refresh_tokens::create(&state.pool, user_id, &hash, expires_at).await?;

    Ok(Json(AuthResponse {
        access_token,
        refresh_token: raw_refresh,
        expires_in: state.config.jwt_expiry_secs,
        user: UserInfo {
            id: user_id,
            email: email.to_owned(),
            role: role.to_owned(),
        },
    }))
}

fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{auth::password::hash_password, config::AppConfig, routes::build_router, state::AppState};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use std::sync::Arc;
    use tower::ServiceExt;

    async fn test_app() -> (axum::Router, AppState) {
        let config = AppConfig {
            database_url: std::env::var("DATABASE_URL").expect("DATABASE_URL required"),
            jwt_secret: "test-secret-that-is-at-least-32-chars!!".into(),
            jwt_expiry_secs: 3600,
            refresh_expiry_days: 30,
            host: "127.0.0.1".into(),
            port: 8080,
        };
        let pool = via_db::connect(&config.database_url).await.unwrap();
        let state = AppState { pool, config: Arc::new(config) };
        let router = build_router(state.clone());
        (router, state)
    }

    fn json_body(val: serde_json::Value) -> Body {
        Body::from(serde_json::to_vec(&val).unwrap())
    }

    #[tokio::test]
    #[ignore]
    async fn setup_init_creates_admin() {
        let (app, _) = test_app().await;
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/setup/init")
                    .header("content-type", "application/json")
                    .body(json_body(serde_json::json!({
                        "email": format!("admin_{}@via.test", Uuid::new_v4()),
                        "password": "Admin1234!"
                    })))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(
            resp.status() == StatusCode::OK || resp.status() == StatusCode::CONFLICT,
            "expected 200 or 409, got {}",
            resp.status()
        );
    }

    #[tokio::test]
    #[ignore]
    async fn login_returns_jwt() {
        let (app, state) = test_app().await;
        let email = format!("login_{}@via.test", Uuid::new_v4());
        let password = "Admin1234!";
        let hash = hash_password(password).unwrap();
        via_db::queries::users::create(&state.pool, &email, &hash, "admin")
            .await
            .unwrap();

        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/login")
                    .header("content-type", "application/json")
                    .body(json_body(serde_json::json!({
                        "email": email,
                        "password": password
                    })))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::OK);
        let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json["access_token"].is_string());
        assert!(json["refresh_token"].is_string());
    }

    #[tokio::test]
    #[ignore]
    async fn login_wrong_password_returns_401() {
        let (app, state) = test_app().await;
        let email = format!("badpw_{}@via.test", Uuid::new_v4());
        let hash = hash_password("correct").unwrap();
        via_db::queries::users::create(&state.pool, &email, &hash, "operator")
            .await
            .unwrap();

        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/login")
                    .header("content-type", "application/json")
                    .body(json_body(serde_json::json!({
                        "email": email,
                        "password": "wrong"
                    })))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    #[ignore]
    async fn refresh_rotates_token() {
        let (app, state) = test_app().await;
        let email = format!("refresh_{}@via.test", Uuid::new_v4());
        let hash = hash_password("Admin1234!").unwrap();
        via_db::queries::users::create(&state.pool, &email, &hash, "operator")
            .await
            .unwrap();

        // Login to get initial tokens
        let login_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/login")
                    .header("content-type", "application/json")
                    .body(json_body(serde_json::json!({
                        "email": email,
                        "password": "Admin1234!"
                    })))
                    .unwrap(),
            )
            .await
            .unwrap();
        let body = axum::body::to_bytes(login_resp.into_body(), usize::MAX).await.unwrap();
        let login_json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let refresh_token = login_json["refresh_token"].as_str().unwrap().to_owned();

        // Use refresh token
        let refresh_resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/refresh")
                    .header("content-type", "application/json")
                    .body(json_body(serde_json::json!({ "refresh_token": refresh_token })))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(refresh_resp.status(), StatusCode::OK);
        let body = axum::body::to_bytes(refresh_resp.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json["access_token"].is_string());
        assert_ne!(json["refresh_token"].as_str().unwrap(), refresh_token);
    }
}
