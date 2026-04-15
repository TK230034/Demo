#!/bin/bash

echo "========================================" echo "SOR - 配送伝票OCRアプリケーション"
echo "セットアップスクリプト"
echo "========================================"
echo ""

# フロントエンド
echo "[1/3] フロントエンドのセットアップ..."
cd frontend
npm install
cd ..
echo "✓ フロントエンドのセットアップ完了"
echo ""

# Rust API
echo "[2/3] Rust APIのセットアップ..."
cd backend-rust
cargo build
cd ..
echo "✓ Rust APIのセットアップ完了"
echo ""

# Python OCRサービス
echo "[3/3] Python OCRサービスのセットアップ..."
cd backend-python
uv sync
cp .env.example .env
echo "✓ Python OCRサービスのセットアップ完了"
echo ""

echo "========================================"
echo "セットアップが完了しました！"
echo ""
echo "次のステップ:"
echo "1. backend-python/.env ファイルを編集してLM-Studioの設定を確認"
echo "2. LM-Studioを起動してQwen3 Visionモデルをロード"
echo "3. ./scripts/dev.sh でサーバーを起動"
echo "========================================"
