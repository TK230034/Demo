# SOL - OCRアプリケーション

## プロジェクト概要

ローカルLLM（Qwen3 Vision）を使用した配送伝票OCR・一覧化アプリケーション

手書きやフォーマット外の配送伝票をOCRして、データを抽出・一覧化することで、
手作業での転記作業を削減し、業務効率化を実現する。

## 要件定義

### 1. アプリケーションの目的・用途

**目的:** 手書きやフォーマット外の配送伝票をOCRして一覧化する

**解決する課題:**
- 手書き伝票の手作業転記による時間とコストの削減
- 様々なフォーマットの伝票を統一的に処理
- 転記ミスの削減

### 2. 対象となる文書・データ

- 配送伝票（手書き）
- 配送伝票（印刷・フォーマット外）
- 各種配送業者の伝票

### 3. 入力形式

- [x] PDF（基本的な入力形式）
- [x] 画像（PNG/JPG）

**処理フロー:**
1. PDFファイルを受け取る
2. PDF→PNG形式に変換（ローカルLLMの精度向上のため）
3. PNG画像をOCR処理

**理由:** ローカルLLM（Vision Model）はPNG形式の方が精度が高い傾向がある

### 4. 出力形式

- [x] Web画面上で一覧表示

**表示内容:**
- 抽出されたデータを表形式で表示
- 各伝票の処理結果を一覧で確認可能

**将来的な拡張:**
- Excelファイルとしてダウンロード機能
- CSVエクスポート機能

### 5. 処理方法

- [x] ブラウザベースのWebアプリケーション

**使用フロー:**
1. ローカルサーバーを起動
2. ブラウザでアクセス（例: http://localhost:5000）
3. PDFファイルをドラッグ&ドロップまたは選択してアップロード
4. 自動でPDF→PNG変換→OCR処理
5. 抽出結果をWeb画面上に一覧表示

**利点:**
- PCに詳しくない人でも直感的に操作可能
- ブラウザがあれば使える
- ファイルのドラッグ&ドロップで簡単アップロード

### 6. 抽出したい項目・データ

**MVP（最小限の機能）:**
- 車番
- 引き取り場所
- 搬入場所
- 搬入先

**将来追加予定の項目:**
- 受注No
- 引取可能日
- 搬送希望日
- 金額
- 備考
- その他必要に応じて

### 7. 特別な要件・機能

**検討中の機能:**
- 複数ファイルの一括処理
- 処理結果の保存・履歴管理
- データの手動修正機能
- エラー通知機能

### 8. 技術スタック（確定）

#### アーキテクチャ: 3層構成（マイクロサービス）

```
┌─────────────────────────────────────┐
│  フロントエンド                      │
│  React + TypeScript + Vite          │
└──────────────┬──────────────────────┘
               │ HTTP/REST API
┌──────────────▼──────────────────────┐
│  メインAPI (Rust + Axum)            │
│  - ルーティング                      │
│  - 認証・認可                        │
│  - DB操作 (SQLite)                  │
│  - ファイルアップロード               │
└──────────────┬──────────────────────┘
               │ HTTP/REST API
┌──────────────▼──────────────────────┐
│  OCR処理サービス (Python + FastAPI)  │
│  - PDF → PNG変換 (pdf2image)        │
│  - 画像前処理 (Pillow)               │
│  - LLM OCR (OpenAI client)          │
└─────────────────────────────────────┘
```

#### フロントエンド

**技術:**
- React 18+
- TypeScript 5+
- Vite 5+
- Axios（HTTP通信）

**機能:**
- PDFファイルのドラッグ&ドロップアップロード
- OCR処理結果の一覧表示（テーブル）
- 処理状況の表示
- データの手動修正機能（将来）

#### バックエンド: メインAPI（Rust）

**技術:**
- Rust 1.75+
- Axum 0.7（Webフレームワーク）
- Tokio 1.0（非同期ランタイム）
- rusqlite 0.31（SQLiteクライアント）
- tower-http（CORS, ファイルサーブ）
- reqwest 0.11（HTTPクライアント）

**機能:**
- RESTful API提供
- ファイルアップロード処理
- OCRサービスへのリクエスト転送
- SQLiteでのデータ永続化
- 処理結果の履歴管理

**エンドポイント（予定）:**
- `POST /api/upload` - PDFファイルアップロード
- `GET /api/results` - 処理結果一覧取得
- `GET /api/results/:id` - 特定の処理結果取得
- `PUT /api/results/:id` - 処理結果の手動修正
- `DELETE /api/results/:id` - 処理結果削除

#### バックエンド: OCR処理サービス（Python）

**技術:**
- Python 3.12+
- FastAPI 0.110+
- Uvicorn 0.29+（ASGIサーバー）
- pdf2image 1.17+
- Pillow 12.1+
- OpenAI 2.14+
- python-dotenv 1.0+

**機能:**
- PDF → PNG変換（DPI=300）
- 画像前処理（必要に応じて）
- ローカルLLM（OpenAI互換API）でOCR処理
- 抽出データのJSON形式レスポンス

**エンドポイント（予定）:**
- `POST /ocr/process` - PDFまたは画像をOCR処理

#### データベース

**技術:**
- SQLite 3

**スキーマ（予定）:**
```sql
CREATE TABLE ocr_results (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    filename TEXT NOT NULL,
    vehicle_number TEXT,        -- 車番
    pickup_location TEXT,       -- 引き取り場所
    delivery_location TEXT,     -- 搬入場所
    delivery_destination TEXT,  -- 搬入先
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

#### 外部サービス

**ローカルLLM:**
- LM-Studio（ローカルLLMサーバー）
- Qwen3 Vision言語モデル（qwen3-vl-8b-instruct-mlx）
- OpenAI互換APIエンドポイント: `http://127.0.0.1:1234`

### 9. 環境要件

**必須:**
- Rust 1.75+（rustup経由でインストール）
- Python 3.12+（uv推奨）
- Node.js 20+（フロントエンドビルド用）
- LM-Studio（ローカルLLMサーバー）
- poppler-utils（PDF変換用）

**推奨:**
- GPU（CUDA/Metal対応）- LLM推論高速化
- メモリ16GB以上

**OS:**
- macOS（M1/M2/M3推奨）
- Linux（Ubuntu 22.04+）
- Windows（WSL2推奨）

---

## システムアーキテクチャ

### 処理フロー

```
1. ユーザーがブラウザでPDFをアップロード
   ↓
2. フロントエンド(React) → メインAPI(Rust)
   POST /api/upload
   ↓
3. Rust APIがファイルを受け取り、一時保存
   ↓
4. Rust API → Python OCRサービス
   POST /ocr/process
   ↓
5. Python: PDF → PNG変換（pdf2image）
   ↓
6. Python: PNG画像をBase64エンコード
   ↓
7. Python: ローカルLLM(Qwen3 Vision)でOCR処理
   ↓
8. Python: 抽出データ（車番、引き取り場所等）をJSON形式で返却
   ↓
9. Rust API: 結果をSQLiteに保存
   ↓
10. Rust API → フロントエンド: 結果を返却
   ↓
11. フロントエンド: テーブルで結果を表示
```

### 技術選定の理由

**Rust（メインAPI）:**
- 高速なファイルI/O処理
- 低メモリ使用量
- シングルバイナリでデプロイが容易
- 型安全で実行時エラーが少ない
- 将来的なスケーリングに対応しやすい

**Python（OCR処理）:**
- pdf2image、Pillowなど画像処理ライブラリが豊富
- OpenAI公式クライアントが最も成熟
- solusion_devのコードを流用可能
- AI/MLエコシステムが強力

**TypeScript（フロントエンド）:**
- 型安全で開発体験が良い
- Reactエコシステムが充実
- モダンなUIを簡単に構築可能

**マイクロサービス化の理由:**
- OCR処理（重い）とメインAPI（軽い）を分離
- OCR処理だけスケールアウト可能
- 各サービスを独立して開発・デプロイ可能
- 適材適所で言語を選択

### チーム開発体制

**開発チーム構成（想定）:**
- フロントエンド担当（TypeScript/React）
- バックエンド（Rust API）担当
- バックエンド（Python OCR）担当

**担当領域の分離:**

| 領域 | 技術 | 担当者の必要スキル |
|-----|------|------------------|
| フロントエンド | TypeScript + React | TypeScript, React, UI/UX |
| メインAPI | Rust + Axum | Rust, 非同期処理, SQLite |
| OCR処理 | Python + FastAPI | Python, 画像処理, AI/ML |

**チーム開発のメリット:**
- 各サービスが独立しているため、並行開発が可能
- 言語ごとに専門性を活かせる
- API仕様さえ決まれば、各チームが独立して開発できる
- コードレビューも担当領域ごとに実施可能

**開発フロー:**
1. API仕様の策定（全員で合意）
2. 各チームが並行開発
3. APIモックを使った開発
4. 統合テスト

---

## 競合分析

### 商用AI-OCRサービス

#### ジンベイGenOCR（2025年6月リリース）

**良いところ:**
- 手書き文字認識精度が99%以上
- テンプレート設定がほぼ不要（初期設定ゼロ）
- 非定型フォーマットに対応
- 多言語対応（日本語、英語、中国語）
- CSV、Excel、JSON出力が可能

**悪いところ:**
- 月額2.5万円〜3万円 + 初期費用20万円と高コスト
- クラウドサービスのためデータを外部送信する必要がある
- 経理・会計業務に特化しており、配送伝票に最適化されていない

#### DiPcore AI-OCR（2023年1月〜）

**良いところ:**
- ヤマト運輸が導入し、送り状の90%デジタル化に成功
- 手書き文字認識精度が高い
- 文字位置の自動検出・補正機能
- 基幹システムとの連携が可能

**悪いところ:**
- 料金体系が不明瞭
- クラウドサービスのためセキュリティ懸念
- 100%の認識精度ではない（人間の確認作業が必要）
- 導入コストが高い

#### その他商用サービス（FormOCR、Tegaki、eas等）

**共通の良いところ:**
- 高精度な手書き認識
- サポート体制が充実
- 継続的なアップデート

**共通の悪いところ:**
- 月額費用が数万円〜と高額
- クラウド型が多く、データを外部送信する必要がある
- ベンダーロックインのリスク
- カスタマイズに追加費用が必要

### オープンソースOCR

#### Tesseract OCR（Google開発）

**良いところ:**
- 完全無料・オープンソース
- 100以上の言語対応（日本語含む）
- ローカル実行可能（データ外部送信不要）
- Python統合が容易（pytesseract）

**悪いところ:**
- 手書き文字認識精度が低い（印刷文字向け）
- 非定型フォーマットへの対応が弱い
- 前処理・後処理を自分で実装する必要がある
- サポートがコミュニティベース

#### EasyOCR（Python）

**良いところ:**
- 無料・オープンソース
- 80以上の言語対応
- Tesseractより実装が簡単
- ローカル実行可能

**悪いところ:**
- 手書き文字認識精度が商用サービスより劣る
- 処理速度が遅い場合がある
- サポートがコミュニティベース

### このプロジェクトの差別化ポイント

| 項目 | 商用AI-OCR | OSS OCR | **このプロジェクト** |
|------|-----------|---------|------------------|
| **コスト** | 月額数万円 | 無料 | **無料** |
| **手書き認識** | 高精度 | 低精度 | **高精度（LLM活用）** |
| **セキュリティ** | データ外部送信 | ローカル | **完全ローカル** |
| **柔軟性** | 低（カスタマイズ有料） | 中 | **高（プロンプト変更可）** |
| **導入難易度** | 低 | 中 | **中〜高** |
| **GUI** | 充実 | なし | **Webアプリで提供** |

**強み:**
- 商用サービスと同等の精度を無料で実現
- データを外部に送信しないためセキュリティが高い
- プロンプト変更で抽出項目を柔軟にカスタマイズ可能
- 使いやすいWebベースのGUIを提供

**弱み:**
- 初期セットアップ（LM-Studio + モデル導入）に技術的知識が必要
- ハードウェア要件が高い（GPU推奨）
- 商用サービスと比べてサポートがない

**戦略:**
初期セットアップの難易度を下げ、使いやすいGUIを提供することで、
「低コスト + 高セキュリティ + 柔軟性」という独自の価値を提供する。

---

## ディレクトリ構成

モノレポ構成（1つのリポジトリに全サービスを配置）

```
sol/
├── frontend/                 # フロントエンド（React + TypeScript）
│   ├── src/
│   │   ├── components/      # Reactコンポーネント
│   │   ├── pages/           # ページコンポーネント
│   │   ├── api/             # APIクライアント
│   │   ├── types/           # TypeScript型定義
│   │   ├── App.tsx
│   │   └── main.tsx
│   ├── public/
│   ├── index.html
│   ├── package.json
│   ├── tsconfig.json
│   └── vite.config.ts
│
├── backend-rust/             # メインAPI（Rust + Axum）
│   ├── src/
│   │   ├── main.rs          # エントリーポイント
│   │   ├── routes/          # ルーティング
│   │   ├── handlers/        # ハンドラー
│   │   ├── models/          # データモデル
│   │   ├── db/              # データベース操作
│   │   └── lib.rs
│   ├── Cargo.toml
│   └── Cargo.lock
│
├── backend-python/           # OCR処理サービス（Python + FastAPI）
│   ├── src/
│   │   ├── main.py          # エントリーポイント
│   │   ├── routers/         # APIルーター
│   │   ├── services/        # ビジネスロジック
│   │   │   ├── pdf_converter.py   # PDF→PNG変換
│   │   │   └── ocr_service.py     # OCR処理
│   │   ├── models/          # Pydanticモデル
│   │   └── config.py        # 設定
│   ├── config/
│   │   └── prompt.md        # OCR用プロンプト
│   ├── pyproject.toml
│   ├── uv.lock
│   └── .env.example
│
├── docs/                     # ドキュメント
│   ├── api/                 # API仕様書
│   │   ├── rust-api.md      # Rust API仕様
│   │   └── python-api.md    # Python API仕様
│   ├── setup/               # セットアップガイド
│   │   ├── development.md   # 開発環境構築
│   │   └── deployment.md    # デプロイ手順
│   └── architecture.md      # アーキテクチャ設計書
│
├── docker/                   # Docker関連
│   ├── docker-compose.yml   # 開発環境用
│   ├── Dockerfile.rust      # Rust API用
│   ├── Dockerfile.python    # Python OCR用
│   └── Dockerfile.frontend  # フロントエンド用
│
├── scripts/                  # 便利スクリプト
│   ├── setup.sh             # 初期セットアップ
│   ├── dev.sh               # 開発サーバー起動
│   └── build.sh             # ビルドスクリプト
│
├── .github/                  # GitHub設定
│   └── workflows/           # CI/CD
│       ├── rust-ci.yml
│       ├── python-ci.yml
│       └── frontend-ci.yml
│
├── README.md                 # プロジェクト全体のREADME
├── CLAUDE.md                 # Claude Code用ガイド
└── .gitignore
```

### モノレポ構成のメリット

1. **API仕様の共有が容易**
   - ドキュメントが1箇所に集約
   - 変更時の同期が簡単

2. **統合テストが容易**
   - 全サービスを一度にクローン
   - ローカルで完全な環境を再現可能

3. **CI/CDの統一**
   - 1つのリポジトリで全サービスのCI/CD管理

4. **コードレビューが効率的**
   - API変更時にフロント・バックエンドの変更を1つのPRで確認可能

---

## 開発環境構築

### 前提条件

以下をインストールしてください:

**必須:**
- [Rust](https://rustup.rs/) 1.75+
- [Python](https://www.python.org/) 3.12+ または [uv](https://github.com/astral-sh/uv)
- [Node.js](https://nodejs.org/) 20+
- [LM-Studio](https://lmstudio.ai/)
- poppler-utils
  - macOS: `brew install poppler`
  - Ubuntu: `sudo apt install poppler-utils`
  - Windows: [Poppler for Windows](http://blog.alivate.com.au/poppler-windows/)

**推奨:**
- [Docker](https://www.docker.com/) & Docker Compose（コンテナ実行用）
- GPU（LLM推論高速化）

### セットアップ手順

```bash
# 1. リポジトリをクローン
git clone <repository-url>
cd sol

# 2. セットアップスクリプトを実行
chmod +x scripts/setup.sh
./scripts/setup.sh

# または手動でセットアップ
# フロントエンド
cd frontend
npm install

# Rust API
cd ../backend-rust
cargo build

# Python OCRサービス
cd ../backend-python
uv sync
cp .env.example .env
# .envファイルを編集してLM-StudioのURLとモデルを設定

# 3. LM-Studioでモデルをロード
# - LM-Studioを起動
# - Qwen3 Vision言語モデル（qwen3-vl-8b-instruct-mlx）をダウンロード
# - ローカルサーバーを起動（http://127.0.0.1:1234）
```

### 開発サーバー起動

```bash
# 全サービスを一括起動（推奨）
./scripts/dev.sh

# または個別に起動
# Terminal 1: Rust API
cd backend-rust
cargo run

# Terminal 2: Python OCRサービス
cd backend-python
uv run uvicorn src.main:app --reload --port 8001

# Terminal 3: フロントエンド
cd frontend
npm run dev
```

### アクセスURL

- フロントエンド: http://localhost:5173
- Rust API: http://localhost:8000
- Python OCRサービス: http://localhost:8001
- LM-Studio: http://localhost:1234

---

## 開発ワークフロー

### ブランチ戦略

```
main                 # 本番用ブランチ
├── develop          # 開発用ブランチ
    ├── feature/frontend-upload-ui      # フロントエンド機能
    ├── feature/rust-api-upload         # Rust API機能
    └── feature/python-ocr-integration  # Python OCR機能
```

### コミットメッセージ規約

```
<type>(<scope>): <subject>

type:
- feat: 新機能
- fix: バグ修正
- docs: ドキュメント
- style: フォーマット
- refactor: リファクタリング
- test: テスト
- chore: その他

scope:
- frontend: フロントエンド
- rust: Rust API
- python: Python OCR
- docs: ドキュメント

例:
feat(frontend): PDFアップロードコンポーネントを追加
fix(rust): ファイルアップロード時のエラーハンドリング修正
docs(api): Rust API仕様書を更新
```

### プルリクエストフロー

1. `develop`ブランチから`feature/*`ブランチを作成
2. 機能実装
3. ローカルでテスト
4. プルリクエスト作成
5. コードレビュー
6. CI/CD通過確認
7. `develop`ブランチにマージ

---

## テスト

### フロントエンド

```bash
cd frontend
npm run test        # ユニットテスト
npm run test:e2e    # E2Eテスト（将来）
```

### Rust API

```bash
cd backend-rust
cargo test          # ユニットテスト
cargo test --test integration_tests  # 統合テスト
```

### Python OCRサービス

```bash
cd backend-python
uv run pytest       # ユニットテスト
```

---

## デプロイ

### Docker Composeでデプロイ

```bash
# 本番用ビルド
docker-compose -f docker/docker-compose.yml up -d

# または個別ビルド
cd backend-rust
cargo build --release

cd ../backend-python
uv build

cd ../frontend
npm run build
```

---

## API仕様詳細

### Rust API (http://localhost:8000)

#### POST /api/upload

PDFファイルをアップロードしてOCR処理を開始

**リクエスト:**
```
Content-Type: multipart/form-data

file: <PDFファイル>
```

**レスポンス:**
```json
{
  "id": 1,
  "filename": "invoice_001.pdf",
  "vehicle_number": "品川 500 あ 1234",
  "pickup_location": "東京都品川区大崎1-2-3",
  "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
  "delivery_destination": "横浜物流センター",
  "created_at": "2026-01-09T14:30:00Z",
  "updated_at": "2026-01-09T14:30:00Z"
}
```

**ステータスコード:**
- `200 OK`: 処理成功
- `400 Bad Request`: ファイル形式不正
- `500 Internal Server Error`: サーバーエラー

---

#### GET /api/results

OCR処理結果の一覧を取得

**リクエスト:**
```
GET /api/results?limit=10&offset=0
```

**パラメータ:**
- `limit` (optional): 取得件数（デフォルト: 10）
- `offset` (optional): オフセット（デフォルト: 0）

**レスポンス:**
```json
{
  "total": 25,
  "results": [
    {
      "id": 1,
      "filename": "invoice_001.pdf",
      "vehicle_number": "品川 500 あ 1234",
      "pickup_location": "東京都品川区大崎1-2-3",
      "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
      "delivery_destination": "横浜物流センター",
      "created_at": "2026-01-09T14:30:00Z",
      "updated_at": "2026-01-09T14:30:00Z"
    },
    ...
  ]
}
```

---

#### GET /api/results/:id

特定のOCR処理結果を取得

**リクエスト:**
```
GET /api/results/1
```

**レスポンス:**
```json
{
  "id": 1,
  "filename": "invoice_001.pdf",
  "vehicle_number": "品川 500 あ 1234",
  "pickup_location": "東京都品川区大崎1-2-3",
  "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
  "delivery_destination": "横浜物流センター",
  "created_at": "2026-01-09T14:30:00Z",
  "updated_at": "2026-01-09T14:30:00Z"
}
```

**ステータスコード:**
- `200 OK`: 取得成功
- `404 Not Found`: 該当データなし

---

#### PUT /api/results/:id

OCR処理結果を手動修正

**リクエスト:**
```json
{
  "vehicle_number": "品川 500 い 5678",
  "pickup_location": "東京都渋谷区渋谷1-1-1",
  "delivery_location": "神奈川県川崎市川崎区港町2-3-4",
  "delivery_destination": "川崎倉庫"
}
```

**レスポンス:**
```json
{
  "id": 1,
  "filename": "invoice_001.pdf",
  "vehicle_number": "品川 500 い 5678",
  "pickup_location": "東京都渋谷区渋谷1-1-1",
  "delivery_location": "神奈川県川崎市川崎区港町2-3-4",
  "delivery_destination": "川崎倉庫",
  "created_at": "2026-01-09T14:30:00Z",
  "updated_at": "2026-01-09T15:00:00Z"
}
```

**ステータスコード:**
- `200 OK`: 更新成功
- `400 Bad Request`: バリデーションエラー
- `404 Not Found`: 該当データなし

---

#### DELETE /api/results/:id

OCR処理結果を削除

**リクエスト:**
```
DELETE /api/results/1
```

**レスポンス:**
```json
{
  "message": "削除しました"
}
```

**ステータスコード:**
- `200 OK`: 削除成功
- `404 Not Found`: 該当データなし

---

### Python OCRサービス (http://localhost:8001)

#### POST /ocr/process

PDFまたは画像をOCR処理

**リクエスト:**
```
Content-Type: multipart/form-data

file: <PDFまたは画像ファイル>
```

**レスポンス:**
```json
{
  "vehicle_number": "品川 500 あ 1234",
  "pickup_location": "東京都品川区大崎1-2-3",
  "delivery_location": "神奈川県横浜市西区みなとみらい3-4-5",
  "delivery_destination": "横浜物流センター",
  "raw_response": "... LLMの生のレスポンス ...",
  "processing_time": 12.5
}
```

**エラーレスポンス:**
```json
{
  "error": "OCR処理に失敗しました",
  "detail": "LLMサーバーに接続できません"
}
```

**ステータスコード:**
- `200 OK`: 処理成功
- `400 Bad Request`: ファイル形式不正
- `500 Internal Server Error`: OCR処理エラー
- `503 Service Unavailable`: LLMサーバー接続エラー

---

## データベーススキーマ

### ocr_results テーブル

```sql
CREATE TABLE ocr_results (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    filename TEXT NOT NULL,
    vehicle_number TEXT,
    pickup_location TEXT,
    delivery_location TEXT,
    delivery_destination TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

-- インデックス
CREATE INDEX idx_created_at ON ocr_results(created_at DESC);
CREATE INDEX idx_vehicle_number ON ocr_results(vehicle_number);
```

---

