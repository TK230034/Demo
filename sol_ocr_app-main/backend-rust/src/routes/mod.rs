use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use crate::state::AppState;
use crate::handlers::{health, upload, results};
use tower_http::cors::{Any, CorsLayer};
use axum::http::Method;

pub fn create_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        // 開発用設定
        .allow_origin(Any) 
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    Router::new()
        .route("/", get(health::health_check))
        .route("/api/upload", post(upload::upload_file))
        .route("/api/results", get(results::get_results))
        .route("/api/results/:id", get(results::get_result_by_id).put(results::update_result).delete(results::delete_result))
        .layer(cors)
        .with_state(state) // Stateを注入
}
