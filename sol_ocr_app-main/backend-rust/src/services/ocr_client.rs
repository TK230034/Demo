use crate::models::ocr_result::OcrServiceResponse;
use crate::error::ApiError;
use reqwest::Client;
use reqwest::multipart;
use std::path::Path;
use tokio::fs::File;
use tokio_util::codec::{BytesCodec, FramedRead};

pub async fn call_ocr_service(file_path: &Path) -> Result<OcrServiceResponse, ApiError> {
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| ApiError::InternalError(format!("Failed to create HTTP client: {}", e)))?;
    let ocr_service_url = "http://localhost:8001/ocr/process";

    let file = File::open(file_path).await.map_err(|e| ApiError::InternalError(format!("Failed to open file: {}", e)))?;
    
    // ストリームとしてファイルを読み込む
    let stream = FramedRead::new(file, BytesCodec::new());
    let file_body = reqwest::Body::wrap_stream(stream);

    let form = multipart::Form::new()
        .part("file", multipart::Part::stream(file_body).file_name(file_path.file_name().unwrap_or_default().to_string_lossy().to_string())); // ファイル名は重要

    let response = client
        .post(ocr_service_url)
        .multipart(form)
        .send()
        .await
        .map_err(|e| ApiError::OcrServiceError(format!("Failed to connect to OCR service: {}", e)))?;

    if !response.status().is_success() {
        let error_text = response.text().await.unwrap_or_default();
        return Err(ApiError::OcrServiceError(format!("OCR service returned error: {}", error_text)));
    }

    let ocr_result = response.json::<OcrServiceResponse>().await.map_err(|e| ApiError::OcrServiceError(format!("Failed to parse OCR response: {}", e)))?;

    Ok(ocr_result)
}
