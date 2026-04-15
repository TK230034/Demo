import os
import base64
import json
import re
from io import BytesIO
import time
from typing import Dict, Any, List
from PIL import Image
from openai import OpenAI
from ..models.ocr_result import OcrResult

def encode_image(image: Image.Image) -> str:
    """
    PIL ImageをBase64文字列に変換
    """
    buffer = BytesIO()
    image.save(buffer, format="PNG")
    return base64.b64encode(buffer.getvalue()).decode('utf-8')

def parse_llm_response(content: str) -> Dict[str, Any]:
    """
    LLMのレスポンスをパースしてJSONに変換
    """
    try:
        # JSONブロックを抽出
        json_match = re.search(r'```json\n(.*?)\n```', content, re.DOTALL)
        if json_match:
            json_str = json_match.group(1)
        else:
            json_str = content

        result = json.loads(json_str)
        
        # "not found" などを None に正規化
        for key, value in result.items():
            if isinstance(value, str) and value.lower() in ["not found", "read error", "n/a"]:
                result[key] = None
                
        return result
    except Exception as e:
        print(f"Error parsing JSON: {e}")
        # 部分的にでも返すか、エラーとするか
        return {}

async def ocr_image(image: Image.Image) -> Dict[str, Any]:
    """
    画像をOCR処理
    """
    try:
        # プロンプト読み込み
        prompt_path = os.path.join(os.path.dirname(__file__), '../../config/prompt.md')
        if not os.path.exists(prompt_path):
             # フォールバックプロンプト
             system_prompt = "あなたは配送伝票OCRアシスタントです。画像から情報をJSON形式で抽出してください。"
        else:
            with open(prompt_path, "r") as f:
                system_prompt = f.read()

        base64_image = encode_image(image)
        
        llm_url = os.getenv("LLM_URL", "http://127.0.0.1:1234/v1")
        llm_model = os.getenv("LLM_MODEL", "qwen3-vl-8b-instruct-mlx")
        
        client = OpenAI(
            base_url=llm_url,
            api_key="dummy"
        )

        response = client.chat.completions.create(
            model=llm_model,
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

        content = response.choices[0].message.content
        result = parse_llm_response(content)
        
        # OcrResultのフィールドに合わせて整形
        return {
            "vehicle_number": result.get("vehicle_number"),
            "pickup_location": result.get("pickup_location"),
            "delivery_location": result.get("delivery_location"),
            "delivery_destination": result.get("delivery_destination"),
            "raw_response": content
        }

    except Exception as e:
        print(f"OCR Error: {e}")
        raise e
