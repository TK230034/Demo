
# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## プロジェクト概要

**SOL** - 配送伝票OCR・一覧化アプリケーション

手書きやフォーマット外の配送伝票をOCRして、データを抽出・一覧化するWebアプリケーション。
ローカルLLM（Qwen3 Vision）を使用し、完全ローカル実行でセキュリティを確保。

## アーキテクチャ

3層構成のマイクロサービスアーキテクチャ:

1. **フロントエンド**: React + TypeScript + Vite
2. **メインAPI**: Rust + Axum（ファイル管理、DB操作）
3. **OCR処理サービス**: Python + FastAPI（PDF変換、OCR処理）

## ディレクトリ構成

```
sol/
├── frontend/          # React + TypeScript
├── backend-rust/      # Rust + Axum API
├── backend-python/    # Python + FastAPI OCRサービス
├── docs/              # API仕様書、設計書
├── docker/            # Dockerファイル
└── scripts/           # セットアップ・ビルドスクリプト
```

## 開発コマンド

### フロントエンド

```bash
cd frontend
npm install         # 依存関係インストール
npm run dev         # 開発サーバー起動 (http://localhost:5173)
npm run build       # プロダクションビルド
npm run test        # テスト実行
```

### Rust API

```bash
cd backend-rust
cargo build         # ビルド
cargo run           # 実行 (http://localhost:8000)
cargo test          # テスト実行
cargo fmt           # フォーマット
cargo clippy        # リント
```

### Python OCRサービス

```bash
cd backend-python
uv sync             # 依存関係インストール
uv run uvicorn src.main:app --reload --port 8001  # 開発サーバー起動
uv run pytest       # テスト実行
uv run ruff check   # リント
uv run ruff format  # フォーマット
```

### 全サービス一括起動

```bash
./scripts/dev.sh
```

## 技術スタック詳細

### フロントエンド
- React 18+ (UIライブラリ)
- TypeScript 5+ (型付きJavaScript)
- Vite 5+ (ビルドツール)
- Axios (HTTP通信)

### Rust API
- Axum 0.7 (Webフレームワーク)
- Tokio 1.0 (非同期ランタイム)
- rusqlite 0.31 (SQLiteクライアント)
- tower-http (CORS, ファイルサーブ)
- reqwest 0.11 (HTTPクライアント)

### Python OCRサービス
- FastAPI 0.110+ (Webフレームワーク)
- pdf2image 1.17+ (PDF→PNG変換)
- Pillow 12.1+ (画像処理)
- OpenAI 2.14+ (LLM APIクライアント)

### データベース
- SQLite 3

### 外部サービス
- LM-Studio (ローカルLLMサーバー)
- Qwen3 Vision (OCRモデル)

## API仕様

### Rust API (http://localhost:8000)

- `POST /api/upload` - PDFファイルアップロード
- `GET /api/results` - 処理結果一覧取得
- `GET /api/results/:id` - 特定の処理結果取得
- `PUT /api/results/:id` - 処理結果の手動修正
- `DELETE /api/results/:id` - 処理結果削除

### Python OCRサービス (http://localhost:8001)

- `POST /ocr/process` - PDFまたは画像をOCR処理

詳細は `docs/api/` を参照。

## データモデル

### OCR処理結果

```typescript
interface OcrResult {
  id: number;
  filename: string;
  vehicle_number: string;       // 車番
  pickup_location: string;      // 引き取り場所
  delivery_location: string;    // 搬入場所
  delivery_destination: string; // 搬入先
  created_at: string;
  updated_at: string;
}
```

## 開発ガイドライン

### コーディング規約

**Rust:**
- `cargo fmt`でフォーマット
- `cargo clippy`でリント
- エラーハンドリングは`Result`型を使用
- 非同期関数には`async/await`を使用

**Python:**
- `ruff format`でフォーマット
- `ruff check`でリント
- 型ヒントを必ず記載
- Pydanticモデルを使用

**TypeScript:**
- ESLint + Prettierでフォーマット
- `strict`モードを有効化
- `any`型は使用禁止

### コミットメッセージ

```
<type>(<scope>): <subject>

例:
feat(frontend): PDFアップロードコンポーネントを追加
fix(rust): ファイルアップロード時のエラーハンドリング修正
docs(api): Rust API仕様書を更新
```

### ブランチ戦略

- `main`: 本番用
- `develop`: 開発用
- `feature/*`: 機能開発用

## チーム開発

### 担当領域の分離

- フロントエンド担当: `frontend/`
- Rust API担当: `backend-rust/`
- Python OCR担当: `backend-python/`

各サービスが独立しているため、並行開発が可能。
API仕様は`docs/api/`で管理し、変更時は必ず全チームに通知。

## トラブルシューティング

### Rust APIが起動しない

```bash
# SQLiteファイルの権限確認
ls -la backend-rust/*.db

# ポート8000が使用中か確認
lsof -i :8000
```

### Python OCRサービスが起動しない

```bash
# 環境変数の確認
cat backend-python/.env

# LM-Studioの起動確認
curl http://localhost:1234/v1/models
```

### フロントエンドがAPIに接続できない

```bash
# CORS設定を確認
# backend-rust/src/main.rs の CORS設定を確認
```

## 参考リンク

- [Axum Documentation](https://docs.rs/axum/)
- [FastAPI Documentation](https://fastapi.tiangolo.com/)
- [React Documentation](https://react.dev/)
- [LM-Studio](https://lmstudio.ai/)

## 注意事項

- ファイル構成はシンプルに保つこと
- 最新情報やエラー解決にはgemini-cliまたは`gemini -p`を活用すること
- チーム開発のため、API仕様変更時は必ずドキュメントを更新すること
- コミット前に必ずテストを実行すること
