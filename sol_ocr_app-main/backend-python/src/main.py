from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
import uvicorn
import os
from dotenv import load_dotenv

from .routers import ocr

# 環境変数読み込み
load_dotenv()

app = FastAPI(title="SOR OCR Service")

# CORS設定
app.add_middleware(
    CORSMiddleware,
    allow_origins=["*"],
    allow_credentials=True,
    allow_methods=["*"],
    allow_headers=["*"],
)

# ルーター登録
app.include_router(ocr.router)

@app.get("/")
async def health_check():
    return {
        "message": "Python OCR Service is running",
        "version": "0.1.0",
        "status": "healthy"
    }

if __name__ == "__main__":
    host = os.getenv("HOST", "127.0.0.1")
    port = int(os.getenv("PORT", 8001))
    uvicorn.run(app, host=host, port=port)
