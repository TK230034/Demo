# Rust API 詳細仕様書

## 目次

1. [概要](#概要)
2. [エンドポイント一覧](#エンドポイント一覧)
3. [詳細仕様](#詳細仕様)
4. [データモデル](#データモデル)
5. [エラーハンドリング](#エラーハンドリング)
6. [実装詳細](#実装詳細)

---

## 概要

### 基本情報

- **ベースURL**: `http://localhost:8000`
- **プロトコル**: HTTP/1.1
- **Content-Type**: `application/json` (デフォルト)
- **フレームワーク**: Axum 0.7
- **非同期ランタイム**: Tokio 1.0

### 責務

1. RESTful API提供
2. ファイルアップロード処理
3. OCRサービスへのリクエスト転送
4. データベース操作（CRUD）
5. CORS設定
6. エラーハンドリング

---

## エンドポイント一覧

| メソッド | エンドポイント | 説明 | 認証 |
|---------|---------------|------|------|
| GET | `/` | ヘルスチェック | 不要 |
| POST | `/api/upload` | PDFファイルアップロード | 不要 |
| GET | `/api/results` | 処理結果一覧取得 | 不要 |
| GET | `/api/results/:id` | 特定の処理結果取得 | 不要 |
| PUT | `/api/results/:id` | 処理結果の更新 | 不要 |
| DELETE | `/api/results/:id` | 処理結果の削除 | 不要 |

---

## 詳細仕様

### 1. GET `/`

**説明**: ヘルスチェックエンドポイント

**リクエスト:**
```http
GET / HTTP/1.1
Host: localhost:8000
```

**レスポンス:**
```json
{
  "message": "Rust API is running",
  "version": "0.1.0",
  "timestamp": "2026-01-09T15:00:00Z"
}
```

**ステータスコード:**
- `200 OK`: 正常稼働中

**実装:**
```rust
async fn health_check() -> Json<HealthCheckResponse> {
    Json(HealthCheckResponse {
        message: "Rust API is running".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now().to_rfc3339(),
    })
}
```

---

### 2. POST `/api/upload`

**説明**: PDFファイルをアップロードしてOCR処理を開始

**リクエスト:**
```http
POST /api/upload HTTP/1.1
Host: localhost:8000
Content-Type: multipart/form-data; boundary=----WebKitFormBoundary

------WebKitFormBoundary
Content-Disposition: form-data; name="file"; filename="invoice.pdf"
Content-Type: application/pdf

<PDFバイナリデータ>
------WebKitFormBoundary--
```

**リクエストパラメータ:**

| 名前 | 型 | 必須 | 説明 |
|-----|---|------|------|
| file | File | Yes | PDFファイル（最大10MB） |

**処理フロー:**
1. ファイルを受け取る
2. ファイル形式を検証（PDFのみ許可）
3. ファイルサイズを検証（最大10MB）
4. ファイル名をサニタイズ
5. 一時ディレクトリに保存
6. DBに初期レコード作成（status: "processing"）
7. Python OCRサービスにPOST `/ocr/process`
8. OCR結果を受け取る
9. DBを更新（status: "completed"）
10. レスポンス返却

**レスポンス（成功）:**
```json
{
  "id": 1,
  "filename": "invoice.pdf",
  "vehicle_number": "品川 500 あ 1234",
  "pickup_location": "東京都品川区大崎1-2-3",
  "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
  "delivery_destination": "横浜物流センター",
  "status": "completed",
  "created_at": "2026-01-09T15:00:00Z",
  "updated_at": "2026-01-09T15:00:15Z"
}
```

**レスポンス（OCR失敗）:**
```json
{
  "error": "OCR processing failed",
  "detail": "Failed to connect to OCR service",
  "code": "OCR_SERVICE_ERROR"
}
```

**ステータスコード:**
- `200 OK`: 処理成功
- `400 Bad Request`: ファイル形式不正、サイズ超過
- `500 Internal Server Error`: サーバーエラー
- `503 Service Unavailable`: OCRサービス接続エラー

**実装:**
```rust
async fn upload_file(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<OcrResult>, StatusCode> {
    // 1. ファイル受け取り
    while let Some(field) = multipart.next_field().await.unwrap() {
        let name = field.name().unwrap().to_string();
        if name == "file" {
            let filename = field.file_name().unwrap().to_string();
            let data = field.bytes().await.unwrap();

            // 2. バリデーション
            validate_file(&filename, &data)?;

            // 3. 一時保存
            let file_path = save_temp_file(&filename, &data).await?;

            // 4. DB初期レコード作成
            let id = db::insert_initial_record(&state.db, &filename).await?;

            // 5. OCRサービスに送信
            let ocr_result = call_ocr_service(&file_path).await?;

            // 6. DB更新
            db::update_with_ocr_result(&state.db, id, &ocr_result).await?;

            // 7. レスポンス
            return Ok(Json(ocr_result));
        }
    }

    Err(StatusCode::BAD_REQUEST)
}
```

---

### 3. GET `/api/results`

**説明**: OCR処理結果の一覧を取得

**リクエスト:**
```http
GET /api/results?limit=10&offset=0&sort=created_at&order=desc HTTP/1.1
Host: localhost:8000
```

**クエリパラメータ:**

| 名前 | 型 | 必須 | デフォルト | 説明 |
|-----|---|------|----------|------|
| limit | integer | No | 10 | 取得件数（1-100） |
| offset | integer | No | 0 | オフセット |
| sort | string | No | created_at | ソートキー |
| order | string | No | desc | ソート順（asc/desc） |
| vehicle_number | string | No | - | 車番でフィルタ |

**レスポンス:**
```json
{
  "total": 25,
  "limit": 10,
  "offset": 0,
  "results": [
    {
      "id": 1,
      "filename": "invoice_001.pdf",
      "vehicle_number": "品川 500 あ 1234",
      "pickup_location": "東京都品川区大崎1-2-3",
      "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
      "delivery_destination": "横浜物流センター",
      "status": "completed",
      "created_at": "2026-01-09T14:30:00Z",
      "updated_at": "2026-01-09T14:30:00Z"
    },
    ...
  ]
}
```

**ステータスコード:**
- `200 OK`: 取得成功
- `400 Bad Request`: パラメータエラー
- `500 Internal Server Error`: サーバーエラー

**実装:**
```rust
async fn get_results(
    State(state): State<AppState>,
    Query(params): Query<ResultsQuery>,
) -> Result<Json<ResultsResponse>, StatusCode> {
    // バリデーション
    let limit = params.limit.unwrap_or(10).min(100);
    let offset = params.offset.unwrap_or(0);

    // DB取得
    let total = db::count_results(&state.db).await?;
    let results = db::get_results(&state.db, limit, offset).await?;

    Ok(Json(ResultsResponse {
        total,
        limit,
        offset,
        results,
    }))
}
```

---

### 4. GET `/api/results/:id`

**説明**: 特定のOCR処理結果を取得

**リクエスト:**
```http
GET /api/results/1 HTTP/1.1
Host: localhost:8000
```

**パスパラメータ:**

| 名前 | 型 | 説明 |
|-----|---|------|
| id | integer | 処理結果ID |

**レスポンス（成功）:**
```json
{
  "id": 1,
  "filename": "invoice_001.pdf",
  "vehicle_number": "品川 500 あ 1234",
  "pickup_location": "東京都品川区大崎1-2-3",
  "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
  "delivery_destination": "横浜物流センター",
  "status": "completed",
  "created_at": "2026-01-09T14:30:00Z",
  "updated_at": "2026-01-09T14:30:00Z"
}
```

**レスポンス（存在しない）:**
```json
{
  "error": "Result not found",
  "code": "NOT_FOUND"
}
```

**ステータスコード:**
- `200 OK`: 取得成功
- `404 Not Found`: 該当データなし
- `500 Internal Server Error`: サーバーエラー

**実装:**
```rust
async fn get_result_by_id(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<OcrResult>, StatusCode> {
    match db::get_result_by_id(&state.db, id).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::NOT_FOUND),
    }
}
```

---

### 5. PUT `/api/results/:id`

**説明**: OCR処理結果を手動修正

**リクエスト:**
```http
PUT /api/results/1 HTTP/1.1
Host: localhost:8000
Content-Type: application/json

{
  "vehicle_number": "品川 500 い 5678",
  "pickup_location": "東京都渋谷区渋谷1-1-1",
  "delivery_location": "神奈川県川崎市川崎区港町2-3-4",
  "delivery_destination": "川崎倉庫"
}
```

**リクエストボディ:**

| フィールド | 型 | 必須 | 説明 |
|----------|---|------|------|
| vehicle_number | string | No | 車番 |
| pickup_location | string | No | 引き取り場所 |
| delivery_location | string | No | 搬入場所 |
| delivery_destination | string | No | 搬入先 |

**レスポンス:**
```json
{
  "id": 1,
  "filename": "invoice_001.pdf",
  "vehicle_number": "品川 500 い 5678",
  "pickup_location": "東京都渋谷区渋谷1-1-1",
  "delivery_location": "神奈川県川崎市川崎区港町2-3-4",
  "delivery_destination": "川崎倉庫",
  "status": "completed",
  "created_at": "2026-01-09T14:30:00Z",
  "updated_at": "2026-01-09T15:00:00Z"
}
```

**ステータスコード:**
- `200 OK`: 更新成功
- `400 Bad Request`: バリデーションエラー
- `404 Not Found`: 該当データなし
- `500 Internal Server Error`: サーバーエラー

**実装:**
```rust
async fn update_result(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(update): Json<UpdateRequest>,
) -> Result<Json<OcrResult>, StatusCode> {
    // バリデーション
    validate_update(&update)?;

    // DB更新
    db::update_result(&state.db, id, &update).await?;

    // 更新後のデータを取得
    let result = db::get_result_by_id(&state.db, id).await?;
    Ok(Json(result))
}
```

---

### 6. DELETE `/api/results/:id`

**説明**: OCR処理結果を削除

**リクエスト:**
```http
DELETE /api/results/1 HTTP/1.1
Host: localhost:8000
```

**パスパラメータ:**

| 名前 | 型 | 説明 |
|-----|---|------|
| id | integer | 処理結果ID |

**レスポンス:**
```json
{
  "message": "削除しました",
  "id": 1
}
```

**ステータスコード:**
- `200 OK`: 削除成功
- `404 Not Found`: 該当データなし
- `500 Internal Server Error`: サーバーエラー

**実装:**
```rust
async fn delete_result(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<DeleteResponse>, StatusCode> {
    db::delete_result(&state.db, id).await?;

    Ok(Json(DeleteResponse {
        message: "削除しました".to_string(),
        id,
    }))
}
```

---

## データモデル

### OcrResult

```rust
#[derive(Debug, Serialize, Deserialize)]
pub struct OcrResult {
    pub id: i64,
    pub filename: String,
    pub vehicle_number: Option<String>,
    pub pickup_location: Option<String>,
    pub delivery_location: Option<String>,
    pub delivery_destination: Option<String>,
    pub status: String,  // "processing" | "completed" | "failed"
    pub created_at: String,
    pub updated_at: String,
}
```

### UpdateRequest

```rust
#[derive(Debug, Deserialize)]
pub struct UpdateRequest {
    pub vehicle_number: Option<String>,
    pub pickup_location: Option<String>,
    pub delivery_location: Option<String>,
    pub delivery_destination: Option<String>,
}
```

### ResultsQuery

```rust
#[derive(Debug, Deserialize)]
pub struct ResultsQuery {
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    pub sort: Option<String>,
    pub order: Option<String>,
    pub vehicle_number: Option<String>,
}
```

---

## エラーハンドリング

### エラーレスポンス形式

```json
{
  "error": "エラーメッセージ",
  "detail": "詳細情報",
  "code": "ERROR_CODE",
  "timestamp": "2026-01-09T15:00:00Z"
}
```

### エラーコード一覧

| コード | 説明 | HTTPステータス |
|-------|------|--------------|
| INVALID_FILE_FORMAT | ファイル形式不正 | 400 |
| FILE_TOO_LARGE | ファイルサイズ超過 | 400 |
| VALIDATION_ERROR | バリデーションエラー | 400 |
| NOT_FOUND | リソースが見つからない | 404 |
| OCR_SERVICE_ERROR | OCRサービスエラー | 503 |
| DATABASE_ERROR | データベースエラー | 500 |
| INTERNAL_ERROR | 内部エラー | 500 |

### エラーハンドリング実装

```rust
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
                "Invalid file format",
                "INVALID_FILE_FORMAT",
            ),
            ApiError::FileTooLarge => (
                StatusCode::BAD_REQUEST,
                "File too large",
                "FILE_TOO_LARGE",
            ),
            // ... 他のエラー
        };

        let body = json!({
            "error": error_message,
            "code": code,
            "timestamp": Utc::now().to_rfc3339(),
        });

        (status, Json(body)).into_response()
    }
}
```

---

## 実装詳細

### ディレクトリ構成

```
backend-rust/
├── src/
│   ├── main.rs              # エントリーポイント
│   ├── routes/
│   │   └── mod.rs           # ルーティング定義
│   ├── handlers/
│   │   ├── mod.rs
│   │   ├── upload.rs        # アップロードハンドラー
│   │   ├── results.rs       # 結果取得ハンドラー
│   │   └── health.rs        # ヘルスチェック
│   ├── models/
│   │   ├── mod.rs
│   │   └── ocr_result.rs    # データモデル
│   ├── db/
│   │   ├── mod.rs
│   │   └── operations.rs    # DB操作
│   ├── services/
│   │   └── ocr_client.rs    # OCRサービスクライアント
│   └── error.rs             # エラー定義
└── Cargo.toml
```

### 主要な依存関係

```toml
[dependencies]
axum = "0.7"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
tower-http = { version = "0.5", features = ["fs", "cors", "trace"] }
reqwest = { version = "0.11", features = ["json", "multipart"] }
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
chrono = { version = "0.4", features = ["serde"] }
```

### CORS設定

```rust
let cors = CorsLayer::new()
    .allow_origin("http://localhost:5173".parse::<HeaderValue>()?)
    .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
    .allow_headers([CONTENT_TYPE, AUTHORIZATION]);
```

### ロギング設定

```rust
tracing_subscriber::fmt()
    .with_max_level(tracing::Level::DEBUG)
    .init();
```

---

## テスト

### ユニットテスト

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_upload_file() {
        // テスト実装
    }

    #[tokio::test]
    async fn test_get_results() {
        // テスト実装
    }
}
```

### 統合テスト

```rust
// tests/integration_tests.rs
#[tokio::test]
async fn test_upload_and_retrieve() {
    // 統合テスト実装
}
```

---

## パフォーマンス

### 想定性能

- **ファイルアップロード処理**: ~100ms
- **DB操作**: ~10ms
- **OCRサービス呼び出し**: 5〜20秒（ボトルネック）
- **結果一覧取得**: ~50ms

### 最適化ポイント

1. **接続プール**: SQLite接続の再利用
2. **非同期I/O**: tokioによる非同期処理
3. **キャッシング**: 頻繁にアクセスされるデータのキャッシュ
4. **ストリーミング**: 大きなファイルのストリーミング処理

---

## セキュリティ

### ファイルアップロード

- **ファイルサイズ制限**: 最大10MB
- **ファイル形式検証**: Magic Numberチェック
- **ファイル名サニタイズ**: パストラバーサル対策

### SQLインジェクション対策

- **プリペアドステートメント**: 全てのクエリで使用

### CORS

- **Origin制限**: 開発環境では`localhost:5173`のみ許可
- **本番環境**: 適切なOriginを設定

---

## まとめ

Rust APIは高速で型安全なWebAPIを提供し、フロントエンドとOCRサービスの橋渡しを行う。
非同期処理により効率的なリソース利用を実現し、スケーラブルなアーキテクチャを提供する。
