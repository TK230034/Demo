#!/bin/bash

echo "========================================"
echo "SOR - 開発サーバー起動"
echo "========================================"
echo ""

# 各サービスをバックグラウンドで起動
echo "Rust APIを起動中... (http://localhost:8000)"
cd backend-rust && cargo run &
RUST_PID=$!

echo "Python OCRサービスを起動中... (http://localhost:8001)"
cd backend-python && uv run uvicorn src.main:app --reload --port 8001 &
PYTHON_PID=$!

echo "フロントエンドを起動中... (http://localhost:5173)"
cd frontend && npm run dev &
FRONTEND_PID=$!

echo ""
echo "========================================"
echo "全サービスが起動しました！"
echo ""
echo "アクセスURL:"
echo "  フロントエンド: http://localhost:5173"
echo "  Rust API: http://localhost:8000"
echo "  Python OCR: http://localhost:8001"
echo ""
echo "終了するには Ctrl+C を押してください"
echo "========================================"

# シグナルハンドリング
trap "echo 'サーバーを停止中...'; kill $RUST_PID $PYTHON_PID $FRONTEND_PID; exit" INT TERM

# プロセスを待機
wait
