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

class OcrRequest(BaseModel):
    image_base64: str
    model: Optional[str] = "qwen3-vl-8b-instruct-mlx"
    temperature: Optional[float] = 0.7
    max_tokens: Optional[int] = 1000
