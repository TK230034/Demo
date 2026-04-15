import React, { useState } from 'react';
import { uploadFile, OcrResult } from '../api/ocr';
import { DropZone } from './DropZone';

interface UploadFormProps {
    onUploadSuccess: (result: OcrResult) => void;
}

export const UploadForm: React.FC<UploadFormProps> = ({ onUploadSuccess }) => {
    const [file, setFile] = useState<File | null>(null);
    const [uploading, setUploading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const handleFileSelect = (selectedFile: File) => {
        setFile(selectedFile);
        setError(null);
    };

    const handleFileChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        if (e.target.files && e.target.files[0]) {
            setFile(e.target.files[0]);
            setError(null);
        }
    };

    const handleUpload = async () => {
        if (!file) return;

        setUploading(true);
        setError(null);
        try {
            const result = await uploadFile(file);
            onUploadSuccess(result);
            setFile(null);
            // Reset file input
            const fileInput = document.getElementById('file-upload') as HTMLInputElement;
            if (fileInput) fileInput.value = '';
            // Optionally navigate to detail page
            // navigate(`/results/${result.id}`);
        } catch (err: any) {
            console.error(err);
            let errMsg = 'Upload failed';

            if (err.code === 'ECONNABORTED') {
                errMsg = 'Timeout: Processing took too long.';
            } else if (err.response) {
                errMsg = err.response.data?.error || `Server Error: ${err.response.status} ${err.response.statusText}`;
                if (typeof err.response.data?.detail === 'string') {
                    errMsg += ` (${err.response.data.detail})`;
                }
            } else if (err.request) {
                errMsg = 'Network Error: No response from server. Is the backend running?';
            } else {
                errMsg = err.message;
            }
            setError(errMsg);
        } finally {
            setUploading(false);
        }
    };

    return (
        <div className="card upload-card">
            <h3>PDF アップロード</h3>

            <div className="upload-area">
                <DropZone onFileSelect={handleFileSelect} accept=".pdf" />

                <div className="upload-divider">
                    <span>または</span>
                </div>

                <div className="file-input-wrapper">
                    <input
                        id="file-upload"
                        type="file"
                        accept=".pdf"
                        onChange={handleFileChange}
                        disabled={uploading}
                    />
                </div>
            </div>

            {file && (
                <div className="selected-file">
                    <span className="selected-file__name">📄 {file.name}</span>
                    <span className="selected-file__size">({(file.size / 1024).toFixed(1)} KB)</span>
                </div>
            )}

            <button
                className="btn btn--primary upload-btn"
                onClick={handleUpload}
                disabled={!file || uploading}
            >
                {uploading ? '処理中...' : 'アップロード & OCR'}
            </button>

            {error && <div className="error-message">{error}</div>}
            {uploading && <div className="info-message">処理には10〜20秒かかります...</div>}
        </div>
    );
};
