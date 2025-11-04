use axum::{
    http::StatusCode,
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use thiserror::Error;

use crate::app::db::connect_db;

pub mod auth;
pub mod db;
pub mod routes;

pub type ApiResult<T> = Result<T, ApiError>;

async fn health_check() -> String {
    "Hello world".to_string()
}

pub async fn app() -> Router {
    let pool_state = connect_db().await;
    let app = Router::new()
        .route("/", get(health_check))
        .with_state(pool_state)
        .layer(middleware::from_fn(auth::auth_middleware))
        .route("signin", post(routes::sign_in));
    app
}

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Database error: {0}")]
    Auth(&'static str),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match &self {
            ApiError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            ApiError::Auth(message) => (StatusCode::UNAUTHORIZED, message.to_string()),
        };

        (status, Json(message)).into_response()
    }
}
