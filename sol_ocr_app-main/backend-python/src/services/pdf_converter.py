from pdf2image import convert_from_bytes
from PIL import Image
from typing import List

def convert_pdf_to_images(pdf_bytes: bytes) -> List[Image.Image]:
    """
    PDFをPNG画像に変換

    Args:
        pdf_bytes: PDFファイルのバイト列

    Returns:
        PIL.Image オブジェクトのリスト
    """
    # popplerがインストールされていること前提
    # dpi=300はOCR精度のため
    images = convert_from_bytes(
        pdf_bytes,
        dpi=300, 
        fmt='png'
    )
    return images
