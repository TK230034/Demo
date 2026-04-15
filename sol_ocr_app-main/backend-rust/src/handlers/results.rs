use axum::{
    extract::{Path, Query, State},
    Json,
};

use std::sync::Arc;
use crate::models::ocr_result::{OcrResult, ResultsQuery, UpdateRequest};
use crate::db::operations as db;
use crate::error::ApiError;
use crate::state::AppState; 

#[derive(serde::Serialize)]
pub struct ResultsResponse {
    total: i32,
    limit: i32,
    offset: i32,
    results: Vec<OcrResult>,
}

pub async fn get_results(
    State(state): State<Arc<AppState>>,
    Query(params): Query<ResultsQuery>,
) -> Result<Json<ResultsResponse>, ApiError> {
    let limit = params.limit.unwrap_or(10).min(100);
    let offset = params.offset.unwrap_or(0);

    let total = db::count_results(&state.db).await?;
    let results = db::get_results(&state.db, limit, offset).await?;

    Ok(Json(ResultsResponse {
        total,
        limit,
        offset,
        results,
    }))
}

pub async fn get_result_by_id(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<OcrResult>, ApiError> {
    let result = db::get_result_by_id(&state.db, id).await.map_err(|_| ApiError::NotFound)?;
    Ok(Json(result))
}

pub async fn update_result(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
    Json(update): Json<UpdateRequest>,
) -> Result<Json<OcrResult>, ApiError> {
    // 簡易バリデーション (必要であれば)
    
    db::update_result(&state.db, id, &update).await?;
    let result = db::get_result_by_id(&state.db, id).await.map_err(|_| ApiError::NotFound)?;
    Ok(Json(result))
}

#[derive(serde::Serialize)]
pub struct DeleteResponse {
    message: String,
    id: i64,
}

pub async fn delete_result(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> Result<Json<DeleteResponse>, ApiError> {
    db::delete_result(&state.db, id).await?;
    Ok(Json(DeleteResponse {
        message: "削除しました".to_string(),
        id,
    }))
}
