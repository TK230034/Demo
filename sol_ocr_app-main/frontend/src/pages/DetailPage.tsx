import React, { useEffect, useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { OcrResult, getResultById, updateResult, deleteResult, UpdateRequest } from '../api/ocr';
import { EditForm } from '../components/EditForm';

export const DetailPage: React.FC = () => {
    const { id } = useParams<{ id: string }>();
    const navigate = useNavigate();
    const [result, setResult] = useState<OcrResult | null>(null);
    const [loading, setLoading] = useState(true);
    const [error, setError] = useState<string | null>(null);
    const [editing, setEditing] = useState(false);

    useEffect(() => {
        if (!id) return;

        const fetchResult = async () => {
            try {
                setLoading(true);
                const data = await getResultById(parseInt(id, 10));
                setResult(data);
            } catch (err) {
                setError('データの取得に失敗しました');
                console.error(err);
            } finally {
                setLoading(false);
            }
        };

        fetchResult();
    }, [id]);

    const handleSave = async (data: UpdateRequest) => {
        if (!id) return;
        try {
            const updated = await updateResult(parseInt(id, 10), data);
            setResult(updated);
            setEditing(false);
        } catch (err) {
            console.error(err);
            alert('保存に失敗しました');
        }
    };

    const handleDelete = async () => {
        if (!id || !window.confirm('本当に削除しますか？')) return;
        try {
            await deleteResult(parseInt(id, 10));
            navigate('/');
        } catch (err) {
            console.error(err);
            alert('削除に失敗しました');
        }
    };

    if (loading) {
        return <div className="loading">読み込み中...</div>;
    }

    if (error || !result) {
        return (
            <div className="error-page">
                <h2>エラー</h2>
                <p>{error || 'データが見つかりません'}</p>
                <button className="btn" onClick={() => navigate('/')}>一覧に戻る</button>
            </div>
        );
    }

    return (
        <div className="detail-page">
            <div className="detail-page__header">
                <button className="btn btn--link" onClick={() => navigate('/')}>
                    ← 一覧に戻る
                </button>
                <h1>詳細: {result.filename}</h1>
            </div>

            {editing ? (
                <EditForm
                    result={result}
                    onSave={handleSave}
                    onCancel={() => setEditing(false)}
                />
            ) : (
                <div className="detail-page__content">
                    <div className="detail-card">
                        <div className="detail-card__row">
                            <span className="detail-card__label">ID</span>
                            <span className="detail-card__value">{result.id}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">ファイル名</span>
                            <span className="detail-card__value">{result.filename}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">車番</span>
                            <span className="detail-card__value">{result.vehicle_number || '-'}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">引き取り場所</span>
                            <span className="detail-card__value">{result.pickup_location || '-'}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">搬入場所</span>
                            <span className="detail-card__value">{result.delivery_location || '-'}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">搬入先</span>
                            <span className="detail-card__value">{result.delivery_destination || '-'}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">ステータス</span>
                            <span className={`status-badge status-badge--${result.status}`}>
                                {result.status}
                            </span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">処理時間</span>
                            <span className="detail-card__value">
                                {result.processing_time ? `${result.processing_time.toFixed(2)}秒` : '-'}
                            </span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">作成日時</span>
                            <span className="detail-card__value">{result.created_at}</span>
                        </div>
                        <div className="detail-card__row">
                            <span className="detail-card__label">更新日時</span>
                            <span className="detail-card__value">{result.updated_at}</span>
                        </div>
                    </div>

                    <div className="detail-page__actions">
                        <button className="btn btn--primary" onClick={() => setEditing(true)}>
                            編集
                        </button>
                        <button className="btn btn--danger" onClick={handleDelete}>
                            削除
                        </button>
                    </div>
                </div>
            )}
        </div>
    );
};
