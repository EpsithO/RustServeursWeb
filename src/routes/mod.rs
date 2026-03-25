use axum::{Router, routing::post};

pub mod ingest;

pub fn create_router() -> Router {
    Router::new()
        .route("/ingest", post(ingest::ingest))
}