use axum::Json;
use serde::Serialize;
use chrono::Utc;

#[derive(Serialize)]
pub struct HealthCheckResponse {
    message: String,
    version: String,
    timestamp: String,
}

pub async fn health_check() -> Json<HealthCheckResponse> {
    Json(HealthCheckResponse {
        message: "Rust API is running".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now().to_rfc3339(),
    })
}
