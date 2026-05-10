pub mod auth;
pub mod health;
pub mod pipelines;
pub mod setup;

use crate::state::AppState;
use axum::{
    routing::{get, post},
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:5173".parse().unwrap(),
            "http://localhost".parse().unwrap(),
        ])
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
        ]);

    Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/refresh", post(auth::refresh))
        .route("/api/v1/setup/init", post(setup::init))
        .route("/api/v1/pipelines", get(pipelines::list).post(pipelines::create))
        .route("/api/v1/pipelines/:id", get(pipelines::get).put(pipelines::update).delete(pipelines::delete))
        .route("/api/v1/pipelines/:id/activate", post(pipelines::activate))
        .route("/api/v1/pipelines/:id/pause", post(pipelines::pause))
        .route("/api/v1/pipelines/:id/validate", post(pipelines::validate))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
