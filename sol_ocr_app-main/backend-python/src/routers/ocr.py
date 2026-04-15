from fastapi import APIRouter, UploadFile, File, HTTPException
from typing import Dict, Any
import io
import time
from PIL import Image

from ..services.pdf_converter import convert_pdf_to_images
from ..services.ocr_service import ocr_image
from ..models.ocr_result import OcrResult

router = APIRouter(prefix="/ocr", tags=["ocr"])

@router.get("/models")
async def get_models() -> Dict[str, Any]:
    return {
        "current_model": "qwen3-vl-8b-instruct-mlx", # 実際はenvから取得すべきだが
        "available_models": [
            {
                "id": "qwen3-vl-8b-instruct-mlx",
                "name": "Qwen3 Vision 8B (MLX)",
                "description": "Default local vision model"
            }
        ]
    }

@router.post("/process")
async def process_ocr(file: UploadFile = File(...)) -> Dict[str, Any]:
    try:
        start_time = time.time()
        contents = await file.read()
        filename = file.filename.lower() if file.filename else ""

        images = []
        if filename.endswith(".pdf"):
            images = convert_pdf_to_images(contents)
        else:
            # 画像として試行
            try:
                img = Image.open(io.BytesIO(contents))
                images = [img]
            except Exception:
                 raise HTTPException(status_code=400, detail="Invalid file format")

        if not images:
             raise HTTPException(status_code=400, detail="No readable images found")

        # とりあえず1ページ目だけ処理
        ocr_result = await ocr_image(images[0])
        
        processing_time = time.time() - start_time
        
        return {
            **ocr_result,
            "processing_time": processing_time 
        }

    except HTTPException as he:
        raise he
    except Exception as e:
        import traceback
        traceback.print_exc()
        raise HTTPException(status_code=500, detail=str(e))
