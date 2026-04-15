import pytest
from unittest.mock import MagicMock, patch
from src.services.pdf_converter import convert_pdf_to_images
from src.services.ocr_service import parse_llm_response, ocr_image
from PIL import Image

def test_parse_llm_response():
    # Regular JSON case
    content = 'Here is your JSON:\n```json\n{"vehicle_number": "1234", "pickup_location": "Tokyo"}\n```'
    result = parse_llm_response(content)
    assert result == {"vehicle_number": "1234", "pickup_location": "Tokyo"}

    # Raw JSON case
    content = '{"vehicle_number": "5678"}'
    result = parse_llm_response(content)
    assert result == {"vehicle_number": "5678"}

    # "Not Found" normalization case
    content = '{"vehicle_number": "NOT FOUND", "pickup_location": "Tokio"}'
    result = parse_llm_response(content)
    assert result["vehicle_number"] is None
    assert result["pickup_location"] == "Tokio"

@patch('src.services.pdf_converter.convert_from_bytes')
def test_convert_pdf_to_images(mock_convert):
    # Mocking external library behavior
    mock_convert.return_value = [Image.new('RGB', (100, 100))]
    
    images = convert_pdf_to_images(b"dummy pdf content")
    assert len(images) == 1
    mock_convert.assert_called_once()

@patch('src.services.ocr_service.OpenAI')
@pytest.mark.asyncio
async def test_ocr_image(mock_openai):
    # Mocking OpenAI response
    mock_client = MagicMock()
    mock_completion = MagicMock()
    mock_completion.choices[0].message.content = '```json\n{"vehicle_number": "Test-123", "pickup_location": "Shibuya"}\n```'
    mock_client.chat.completions.create.return_value = mock_completion
    mock_openai.return_value = mock_client

    image = Image.new('RGB', (100, 100))
    result = await ocr_image(image)

    assert result["vehicle_number"] == "Test-123"
    assert result["pickup_location"] == "Shibuya"
    assert "raw_response" in result
