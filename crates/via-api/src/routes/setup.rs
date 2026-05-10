use crate::{
    auth::password::hash_password,
    error::ApiError,
    routes::auth::{issue_tokens, AuthResponse},
    state::AppState,
};
use axum::{extract::State, Json};
use serde::Deserialize;
use via_db::queries;

#[derive(Deserialize)]
pub struct SetupRequest {
    pub email: String,
    pub password: String,
}

pub async fn init(
    State(state): State<AppState>,
    Json(body): Json<SetupRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let n = queries::users::count(&state.pool).await?;
    if n > 0 {
        return Err(ApiError::Conflict("platform already initialized".into()));
    }

    if body.password.len() < 8 {
        return Err(ApiError::BadRequest(
            "password must be at least 8 characters".into(),
        ));
    }

    let hash = hash_password(&body.password)?;
    let user = queries::users::create(&state.pool, &body.email, &hash, "admin").await?;

    issue_tokens(&state, user.id, &user.email, &user.role).await
}
