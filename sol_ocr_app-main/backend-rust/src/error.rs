use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use chrono::Utc;

#[derive(Debug)]
pub enum ApiError {
    InvalidFileFormat,
    FileTooLarge,
    ValidationError(String),
    NotFound,
    OcrServiceError(String),
    DatabaseError(rusqlite::Error),
    InternalError(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message, code) = match self {
            ApiError::InvalidFileFormat => (
                StatusCode::BAD_REQUEST,
                "Invalid file format".to_string(),
                "INVALID_FILE_FORMAT",
            ),
            ApiError::FileTooLarge => (
                StatusCode::BAD_REQUEST,
                "File too large".to_string(),
                "FILE_TOO_LARGE",
            ),
            ApiError::ValidationError(msg) => (
                StatusCode::BAD_REQUEST,
                msg,
                "VALIDATION_ERROR",
            ),
            ApiError::NotFound => (
                StatusCode::NOT_FOUND,
                "Resource not found".to_string(),
                "NOT_FOUND",
            ),
            ApiError::OcrServiceError(msg) => (
                StatusCode::SERVICE_UNAVAILABLE,
                msg,
                "OCR_SERVICE_ERROR",
            ),
            ApiError::DatabaseError(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Database error: {}", err),
                "DATABASE_ERROR",
            ),
            ApiError::InternalError(msg) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                msg,
                "INTERNAL_ERROR",
            ),
        };

        let body = json!({
            "error": error_message,
            "code": code,
            "timestamp": Utc::now().to_rfc3339(),
        });

        (status, Json(body)).into_response()
    }
}

impl From<rusqlite::Error> for ApiError {
    fn from(err: rusqlite::Error) -> Self {
        ApiError::DatabaseError(err)
    }
}
