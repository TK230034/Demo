import React from 'react';
import { useNavigate } from 'react-router-dom';
import { OcrResult } from '../api/ocr';

interface ResultListProps {
    results: OcrResult[];
    onDelete: (id: number) => void;
}

export const ResultList: React.FC<ResultListProps> = ({ results, onDelete }) => {
    const navigate = useNavigate();

    const handleRowClick = (id: number) => {
        navigate(`/results/${id}`);
    };

    return (
        <div className="card">
            <h3>処理結果一覧</h3>
            <div style={{ overflowX: 'auto' }}>
                <table className="result-table">
                    <thead>
                        <tr>
                            <th>ID</th>
                            <th>ファイル名</th>
                            <th>車番</th>
                            <th>引き取り</th>
                            <th>搬入先</th>
                            <th>ステータス</th>
                            <th>日時</th>
                            <th>操作</th>
                        </tr>
                    </thead>
                    <tbody>
                        {results.map((result) => (
                            <tr
                                key={result.id}
                                className="result-row"
                                onClick={() => handleRowClick(result.id)}
                            >
                                <td>{result.id}</td>
                                <td>{result.filename}</td>
                                <td>{result.vehicle_number || '-'}</td>
                                <td>{result.pickup_location || '-'}</td>
                                <td>{result.delivery_destination || '-'}</td>
                                <td>
                                    <span className={`status-badge status-badge--${result.status}`}>
                                        {result.status}
                                    </span>
                                </td>
                                <td>{new Date(result.created_at).toLocaleString('ja-JP')}</td>
                                <td>
                                    <button
                                        className="btn btn--small btn--danger"
                                        onClick={(e) => {
                                            e.stopPropagation();
                                            onDelete(result.id);
                                        }}
                                    >
                                        削除
                                    </button>
                                </td>
                            </tr>
                        ))}
                        {results.length === 0 && (
                            <tr>
                                <td colSpan={8} className="empty-row">結果がありません</td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>
        </div>
    );
};
