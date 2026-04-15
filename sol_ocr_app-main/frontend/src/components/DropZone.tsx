import React, { useCallback, useState } from 'react';

interface DropZoneProps {
    onFileSelect: (file: File) => void;
    accept?: string;
}

export const DropZone: React.FC<DropZoneProps> = ({ onFileSelect, accept = '.pdf' }) => {
    const [isDragging, setIsDragging] = useState(false);

    const handleDragEnter = useCallback((e: React.DragEvent) => {
        e.preventDefault();
        e.stopPropagation();
        setIsDragging(true);
    }, []);

    const handleDragLeave = useCallback((e: React.DragEvent) => {
        e.preventDefault();
        e.stopPropagation();
        setIsDragging(false);
    }, []);

    const handleDragOver = useCallback((e: React.DragEvent) => {
        e.preventDefault();
        e.stopPropagation();
    }, []);

    const handleDrop = useCallback((e: React.DragEvent) => {
        e.preventDefault();
        e.stopPropagation();
        setIsDragging(false);

        const files = e.dataTransfer.files;
        if (files && files.length > 0) {
            const file = files[0];
            if (accept && !file.name.toLowerCase().endsWith(accept.replace('*', ''))) {
                alert(`${accept} ファイルのみ対応しています`);
                return;
            }
            onFileSelect(file);
        }
    }, [onFileSelect, accept]);

    return (
        <div
            className={`drop-zone ${isDragging ? 'drop-zone--active' : ''}`}
            onDragEnter={handleDragEnter}
            onDragLeave={handleDragLeave}
            onDragOver={handleDragOver}
            onDrop={handleDrop}
        >
            <div className="drop-zone__content">
                <span className="drop-zone__icon">📄</span>
                <p className="drop-zone__text">
                    ファイルをドラッグ&ドロップ
                    <br />
                    <span className="drop-zone__subtext">または クリックして選択</span>
                </p>
            </div>
        </div>
    );
};
