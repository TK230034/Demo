# Python OCR API 詳細仕様書

## 目次

1. [概要](#概要)
2. [エンドポイント一覧](#エンドポイント一覧)
3. [詳細仕様](#詳細仕様)
4. [データモデル](#データモデル)
5. [OCR処理フロー](#ocr処理フロー)
6. [エラーハンドリング](#エラーハンドリング)
7. [実装詳細](#実装詳細)

---

## 概要

### 基本情報

- **ベースURL**: `http://localhost:8001`
- **プロトコル**: HTTP/1.1
- **Content-Type**: `application/json` (デフォルト)
- **フレームワーク**: FastAPI 0.110+
- **ASGIサーバー**: Uvicorn 0.29+

### 責務

1. PDF → PNG変換
2. 画像前処理
3. ローカルLLM（Qwen3 Vision）によるOCR処理
4. 抽出データのJSON形式レスポンス

---

## エンドポイント一覧

| メソッド | エンドポイント | 説明 | 認証 |
|---------|---------------|------|------|
| GET | `/` | ヘルスチェック | 不要 |
| POST | `/ocr/process` | OCR処理 | 不要 |
| GET | `/ocr/models` | 利用可能モデル一覧 | 不要 |

---

## 詳細仕様

### 1. GET `/`

**説明**: ヘルスチェックエンドポイント

**リクエスト:**
```http
GET / HTTP/1.1
Host: localhost:8001
```

**レスポンス:**
```json
{
  "message": "Python OCR Service is running",
  "version": "0.1.0",
  "llm_url": "http://127.0.0.1:1234",
  "llm_model": "qwen3-vl-8b-instruct-mlx",
  "status": "healthy"
}
```

**ステータスコード:**
- `200 OK`: 正常稼働中

**実装:**
```python
@app.get("/")
async def health_check():
    return {
        "message": "Python OCR Service is running",
        "version": "0.1.0",
        "llm_url": os.getenv("LLM_URL"),
        "llm_model": os.getenv("LLM_MODEL"),
        "status": "healthy"
    }
```

---

### 2. POST `/ocr/process`

**説明**: PDFまたは画像をOCR処理

**リクエスト:**
```http
POST /ocr/process HTTP/1.1
Host: localhost:8001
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
| file | File | Yes | PDFまたは画像ファイル |

**処理フロー:**
1. ファイルを受け取る
2. ファイル形式を判定（PDF or 画像）
3. PDFの場合、PNG形式に変換（DPI=300）
4. 画像をBase64エンコード
5. LLMにリクエスト送信
6. レスポンスをパース
7. JSONで返却

**レスポンス（成功）:**
```json
{
  "vehicle_number": "品川 500 あ 1234",
  "pickup_location": "東京都品川区大崎1-2-3",
  "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
  "delivery_destination": "横浜物流センター",
  "confidence": {
    "vehicle_number": 0.95,
    "pickup_location": 0.92,
    "delivery_location": 0.98,
    "delivery_destination": 0.89
  },
  "raw_response": "... LLMの生のレスポンス ...",
  "processing_time": 12.5
}
```

**レスポンス（失敗）:**
```json
{
  "error": "OCR processing failed",
  "detail": "Failed to connect to LLM server",
  "code": "LLM_CONNECTION_ERROR"
}
```

**ステータスコード:**
- `200 OK`: 処理成功
- `400 Bad Request`: ファイル形式不正
- `500 Internal Server Error`: OCR処理エラー
- `503 Service Unavailable`: LLMサーバー接続エラー

**実装:**
```python
@app.post("/ocr/process")
async def process_ocr(file: UploadFile = File(...)):
    try:
        # 1. ファイル読み込み
        contents = await file.read()

        # 2. ファイル形式判定
        file_type = detect_file_type(contents)

        # 3. PDF→PNG変換（必要な場合）
        if file_type == "pdf":
            images = convert_pdf_to_images(contents)
        else:
            images = [Image.open(io.BytesIO(contents))]

        # 4. OCR処理
        results = []
        start_time = time.time()

        for image in images:
            result = await ocr_image(image)
            results.append(result)

        processing_time = time.time() - start_time

        # 5. 結果を返す（最初のページのみ）
        return {
            **results[0],
            "processing_time": processing_time
        }

    except Exception as e:
        raise HTTPException(
            status_code=500,
            detail=f"OCR processing failed: {str(e)}"
        )
```

---

### 3. GET `/ocr/models`

**説明**: 利用可能なモデル一覧を取得

**リクエスト:**
```http
GET /ocr/models HTTP/1.1
Host: localhost:8001
```

**レスポンス:**
```json
{
  "current_model": "qwen3-vl-8b-instruct-mlx",
  "available_models": [
    {
      "id": "qwen3-vl-8b-instruct-mlx",
      "name": "Qwen3 Vision 8B (MLX)",
      "description": "高速な推論速度、Apple Silicon最適化",
      "supported_languages": ["ja", "en", "zh"]
    }
  ]
}
```

**ステータスコード:**
- `200 OK`: 取得成功

---

## データモデル

### OcrResult (Pydantic)

```python
from pydantic import BaseModel
from typing import Optional, Dict

class OcrResult(BaseModel):
    vehicle_number: Optional[str] = None
    pickup_location: Optional[str] = None
    delivery_location: Optional[str] = None
    delivery_destination: Optional[str] = None
    confidence: Optional[Dict[str, float]] = None
    raw_response: Optional[str] = None
    processing_time: float
```

### OcrRequest

```python
class OcrRequest(BaseModel):
    image_base64: str
    model: Optional[str] = "qwen3-vl-8b-instruct-mlx"
    temperature: Optional[float] = 0.7
    max_tokens: Optional[int] = 1000
```

---

## OCR処理フロー

### 1. PDF → PNG変換

```python
from pdf2image import convert_from_bytes

def convert_pdf_to_images(pdf_bytes: bytes) -> List[Image.Image]:
    """
    PDFをPNG画像に変換

    Args:
        pdf_bytes: PDFファイルのバイト列

    Returns:
        PIL.Image オブジェクトのリスト
    """
    images = convert_from_bytes(
        pdf_bytes,
        dpi=300,  # 高解像度
        fmt='PNG'
    )
    return images
```

### 2. 画像のBase64エンコード

```python
import base64
from io import BytesIO

def encode_image(image: Image.Image) -> str:
    """
    PIL ImageをBase64文字列に変換

    Args:
        image: PIL.Image オブジェクト

    Returns:
        Base64エンコードされた文字列
    """
    buffer = BytesIO()
    image.save(buffer, format="PNG")
    return base64.b64encode(buffer.getvalue()).decode('utf-8')
```

### 3. LLMへのリクエスト

```python
from openai import OpenAI

async def ocr_image(image: Image.Image) -> Dict:
    """
    画像をOCR処理

    Args:
        image: PIL.Image オブジェクト

    Returns:
        OCR結果の辞書
    """
    # 1. プロンプト読み込み
    with open("config/prompt.md", "r") as f:
        system_prompt = f.read()

    # 2. 画像をBase64エンコード
    base64_image = encode_image(image)

    # 3. OpenAI Client初期化
    client = OpenAI(
        base_url=os.getenv("LLM_URL"),
        api_key="dummy"  # ローカルLLMでは不要
    )

    # 4. リクエスト送信
    response = client.chat.completions.create(
        model=os.getenv("LLM_MODEL"),
        messages=[
            {"role": "system", "content": system_prompt},
            {
                "role": "user",
                "content": [
                    {
                        "type": "text",
                        "text": "この配送伝票の画像から情報を抽出してください。"
                    },
                    {
                        "type": "image_url",
                        "image_url": {
                            "url": f"data:image/png;base64,{base64_image}"
                        }
                    }
                ]
            }
        ],
        temperature=0.7,
        max_tokens=1000
    )

    # 5. レスポンスをパース
    content = response.choices[0].message.content
    result = parse_llm_response(content)

    return result
```

### 4. レスポンスのパース

```python
import json
import re

def parse_llm_response(content: str) -> Dict:
    """
    LLMのレスポンスをパースしてJSONに変換

    Args:
        content: LLMからのレスポンス文字列

    Returns:
        パース後の辞書
    """
    try:
        # JSONブロックを抽出
        json_match = re.search(r'```json\n(.*?)\n```', content, re.DOTALL)
        if json_match:
            json_str = json_match.group(1)
        else:
            # JSONブロックがない場合、全体をJSONとして扱う
            json_str = content

        # JSONをパース
        result = json.loads(json_str)

        # "not found" や "read error" を None に変換
        for key, value in result.items():
            if value in ["not found", "read error"]:
                result[key] = None

        return result

    except json.JSONDecodeError as e:
        raise ValueError(f"Failed to parse LLM response: {e}")
```

---

## エラーハンドリング

### エラーレスポンス形式

```json
{
  "error": "エラーメッセージ",
  "detail": "詳細情報",
  "code": "ERROR_CODE"
}
```

### エラーコード一覧

| コード | 説明 | HTTPステータス |
|-------|------|--------------|
| INVALID_FILE_FORMAT | ファイル形式不正 | 400 |
| PDF_CONVERSION_ERROR | PDF変換エラー | 500 |
| IMAGE_PROCESSING_ERROR | 画像処理エラー | 500 |
| LLM_CONNECTION_ERROR | LLM接続エラー | 503 |
| LLM_RESPONSE_ERROR | LLMレスポンスエラー | 500 |
| PARSE_ERROR | パースエラー | 500 |

### エラーハンドリング実装

```python
from fastapi import HTTPException
from enum import Enum

class ErrorCode(str, Enum):
    INVALID_FILE_FORMAT = "INVALID_FILE_FORMAT"
    PDF_CONVERSION_ERROR = "PDF_CONVERSION_ERROR"
    IMAGE_PROCESSING_ERROR = "IMAGE_PROCESSING_ERROR"
    LLM_CONNECTION_ERROR = "LLM_CONNECTION_ERROR"
    LLM_RESPONSE_ERROR = "LLM_RESPONSE_ERROR"
    PARSE_ERROR = "PARSE_ERROR"

def raise_ocr_error(code: ErrorCode, detail: str):
    status_code_map = {
        ErrorCode.INVALID_FILE_FORMAT: 400,
        ErrorCode.PDF_CONVERSION_ERROR: 500,
        ErrorCode.IMAGE_PROCESSING_ERROR: 500,
        ErrorCode.LLM_CONNECTION_ERROR: 503,
        ErrorCode.LLM_RESPONSE_ERROR: 500,
        ErrorCode.PARSE_ERROR: 500,
    }

    raise HTTPException(
        status_code=status_code_map[code],
        detail={
            "error": code.value,
            "detail": detail,
            "code": code.value
        }
    )
```

---

## 実装詳細

### ディレクトリ構成

```
backend-python/
├── src/
│   ├── main.py              # エントリーポイント
│   ├── routers/
│   │   ├── __init__.py
│   │   └── ocr.py           # OCRエンドポイント
│   ├── services/
│   │   ├── __init__.py
│   │   ├── pdf_converter.py # PDF→PNG変換
│   │   └── ocr_service.py   # OCR処理
│   ├── models/
│   │   ├── __init__.py
│   │   └── ocr_result.py    # Pydanticモデル
│   └── config.py            # 設定
├── config/
│   └── prompt.md            # OCRプロンプト
├── pyproject.toml
└── .env
```

### 主要な依存関係

```toml
[project]
dependencies = [
    "fastapi>=0.110.0",
    "uvicorn>=0.29.0",
    "pdf2image>=1.17.0",
    "pillow>=12.1.0",
    "openai>=2.14.0",
    "python-dotenv>=1.0.0",
    "python-multipart>=0.0.9",
]
```

### 環境変数

```env
# .env
LLM_URL=http://127.0.0.1:1234
LLM_MODEL=qwen3-vl-8b-instruct-mlx
HOST=127.0.0.1
PORT=8001
```

### CORS設定

```python
from fastapi.middleware.cors import CORSMiddleware

app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],  # 本番環境では適切に設定
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)
```

---

## パフォーマンス

### 想定性能

| 処理 | 想定時間 |
|-----|---------|
| PDFファイル受信 | 0.1〜1秒 |
| PDF→PNG変換 | 1〜3秒 |
| Base64エンコード | 0.1〜0.5秒 |
| LLM推論 | 5〜20秒 |
| レスポンスパース | 0.01秒 |
| **合計** | **6〜25秒** |

### 最適化ポイント

1. **PDF変換の並列化**
   ```python
   from concurrent.futures import ThreadPoolExecutor

   with ThreadPoolExecutor() as executor:
       images = list(executor.map(convert_page, pages))
   ```

2. **画像圧縮**
   - 解像度を適切に調整（300 DPI → 150 DPI）
   - JPEG圧縮（品質85%）

3. **バッチ処理**
   - 複数画像を一度に処理

4. **キャッシング**
   - 処理済みファイルのキャッシュ

---

## セキュリティ

### ファイルアップロード

- **ファイルサイズ制限**: FastAPIのデフォルト設定を使用
- **ファイル形式検証**: Magic Numberチェック
- **一時ファイル管理**: 処理後に自動削除

### LLMサーバー接続

- **タイムアウト設定**: 30秒
- **リトライ機能**: 最大3回
- **エラーハンドリング**: 適切なエラーメッセージ

---

## テスト

### ユニットテスト

```python
# tests/test_ocr_service.py
import pytest
from src.services.ocr_service import ocr_image

@pytest.mark.asyncio
async def test_ocr_image():
    # テスト実装
    pass
```

### 統合テスト

```python
# tests/test_integration.py
from fastapi.testclient import TestClient
from src.main import app

client = TestClient(app)

def test_ocr_process():
    with open("tests/fixtures/sample.pdf", "rb") as f:
        response = client.post(
            "/ocr/process",
            files={"file": ("sample.pdf", f, "application/pdf")}
        )

    assert response.status_code == 200
    data = response.json()
    assert "vehicle_number" in data
```

---

## まとめ

Python OCR APIはPDFから画像への変換とローカルLLMによるOCR処理を担当する。
FastAPIの高速性とPythonの豊富なライブラリエコシステムを活用し、
効率的なOCR処理を実現する。
