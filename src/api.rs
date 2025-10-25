use axum::{Router, routing::get};

pub fn router() -> Router {
    Router::new().route("/api", get(|| async { "api" }))
}
