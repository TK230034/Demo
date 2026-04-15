use axum::{
    extract::{Multipart, State},

    Json,
};
use std::sync::Arc;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use std::path::Path;
use uuid::Uuid;

use crate::state::AppState;
use crate::models::ocr_result::OcrResult;
use crate::db::operations as db;
use crate::services::ocr_client;
use crate::error::ApiError;

const MAX_FILE_SIZE: usize = 10 * 1024 * 1024; // 10MB
const UPLOAD_DIR: &str = "uploads";

pub async fn upload_file(
    State(state): State<Arc<AppState>>,
    mut multipart: Multipart,
) -> Result<Json<OcrResult>, ApiError> {
    while let Some(field) = multipart.next_field().await.map_err(|_| ApiError::InvalidFileFormat)? {
        let name = field.name().unwrap_or_default().to_string();
        
        if name == "file" {
            let filename = field.file_name().unwrap_or("unknown.pdf").to_string();
            let data = field.bytes().await.map_err(|_| ApiError::InvalidFileFormat)?;

            // バリデーション
            if data.len() > MAX_FILE_SIZE {
                return Err(ApiError::FileTooLarge);
            }
            if !filename.ends_with(".pdf") {
                 return Err(ApiError::ValidationError("Only PDF files are allowed".to_string()));
            }

            // 一時保存フォルダ作成
            if !Path::new(UPLOAD_DIR).exists() {
                fs::create_dir(UPLOAD_DIR).await.map_err(|e| ApiError::InternalError(e.to_string()))?;
            }

            // ファイル保存 (ユニークな名前で)
            let unique_id = Uuid::new_v4();
            let safe_filename = format!("{}_{}", unique_id, filename);
            let file_path = Path::new(UPLOAD_DIR).join(&safe_filename);
            
            let mut file = File::create(&file_path).await.map_err(|e| ApiError::InternalError(e.to_string()))?;
            file.write_all(&data).await.map_err(|e| ApiError::InternalError(e.to_string()))?;

            // DB初期レコード作成
            let id = db::insert_initial_record(&state.db, &filename).await?;

            // OCRサービス呼び出し
            // 注意: エラーが発生した場合も、DBの状態をfailed更新するなどすべきだが、
            // ここではシンプルにエラーを返す（トランザクションがあればロールバックしたいところ）
            // または、この処理を非同期タスクにするのがベターだが、要件では同期処理フローになっている。
            
            let ocr_result_handle = ocr_client::call_ocr_service(&file_path).await;

            match ocr_result_handle {
                Ok(result) => {
                    // OCR結果をDBに保存
                    // Python側が返すIDは宛にならないので、Rust側のIDを使うか、マージする
                    // モデル定義を見ると ocr_result.id はDBのID。
                    // call_ocr_serviceが返すOcrResultのIDはどうなってる？
                    // PythonはDBを知らないので、レスポンスのIDはダミーか、あるいは含まれないか。
                    // Rust側のモデル OcrResult には id がある。
                    // Pythonからのレスポンスをマージする必要がある。
                    // `update_with_ocr_result` は `vehicle_number` などを更新する。
                    
                    db::update_with_ocr_result(&state.db, id, &result).await?;
                    
                    // 最終的な結果を再取得（タイムスタンプなどがDBで更新されるため）
                    let final_result = db::get_result_by_id(&state.db, id).await?;
                    
                    // 一時ファイル削除 (エラーでも消した方がいいが...)
                    let _ = fs::remove_file(file_path).await;
                    
                    return Ok(Json(final_result));
                }
                Err(e) => {
                    // 失敗ステータスに更新
                    // db::update_status... (未実装だが) - ここでは簡易的にエラーを返すだけにする
                    // 本当は `db::mark_as_failed(id, error_msg)` とかが欲しい
                    let _ = fs::remove_file(file_path).await;
                    return Err(e);
                }
            }
        }
    }

    Err(ApiError::ValidationError("Missing 'file' field".to_string()))
}
