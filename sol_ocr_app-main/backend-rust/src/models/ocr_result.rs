use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct OcrResult {
    pub id: i64,
    pub filename: String,
    pub file_path: Option<String>,
    pub file_size: Option<i64>,
    pub vehicle_number: Option<String>,
    pub pickup_location: Option<String>,
    pub delivery_location: Option<String>,
    pub delivery_destination: Option<String>,
    pub status: String, // "processing" | "completed" | "failed"
    pub error_message: Option<String>,
    pub processing_time: Option<f64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct OcrServiceResponse {
    pub vehicle_number: Option<String>,
    pub pickup_location: Option<String>,
    pub delivery_location: Option<String>,
    pub delivery_destination: Option<String>,
    pub processing_time: Option<f64>,
    // Python側で返す他のフィールドがあればここに追加 (raw_response, confidenceなど)
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct UpdateRequest {
    pub vehicle_number: Option<String>,
    pub pickup_location: Option<String>,
    pub delivery_location: Option<String>,
    pub delivery_destination: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct ResultsQuery {
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub vehicle_number: Option<String>,
}
