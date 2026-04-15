import React, { useState } from 'react';
import { OcrResult, UpdateRequest } from '../api/ocr';

interface EditFormProps {
    result: OcrResult;
    onSave: (data: UpdateRequest) => Promise<void>;
    onCancel: () => void;
}

export const EditForm: React.FC<EditFormProps> = ({ result, onSave, onCancel }) => {
    const [formData, setFormData] = useState<UpdateRequest>({
        vehicle_number: result.vehicle_number || '',
        pickup_location: result.pickup_location || '',
        delivery_location: result.delivery_location || '',
        delivery_destination: result.delivery_destination || '',
    });
    const [saving, setSaving] = useState(false);

    const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
        const { name, value } = e.target;
        setFormData(prev => ({ ...prev, [name]: value }));
    };

    const handleSubmit = async (e: React.FormEvent) => {
        e.preventDefault();
        setSaving(true);
        try {
            await onSave(formData);
        } finally {
            setSaving(false);
        }
    };

    return (
        <form className="edit-form" onSubmit={handleSubmit}>
            <div className="edit-form__field">
                <label htmlFor="vehicle_number">車番</label>
                <input
                    type="text"
                    id="vehicle_number"
                    name="vehicle_number"
                    value={formData.vehicle_number}
                    onChange={handleChange}
                    placeholder="品川 500 あ 1234"
                />
            </div>

            <div className="edit-form__field">
                <label htmlFor="pickup_location">引き取り場所</label>
                <input
                    type="text"
                    id="pickup_location"
                    name="pickup_location"
                    value={formData.pickup_location}
                    onChange={handleChange}
                    placeholder="東京都品川区..."
                />
            </div>

            <div className="edit-form__field">
                <label htmlFor="delivery_location">搬入場所</label>
                <input
                    type="text"
                    id="delivery_location"
                    name="delivery_location"
                    value={formData.delivery_location}
                    onChange={handleChange}
                    placeholder="神奈川県横浜市..."
                />
            </div>

            <div className="edit-form__field">
                <label htmlFor="delivery_destination">搬入先</label>
                <input
                    type="text"
                    id="delivery_destination"
                    name="delivery_destination"
                    value={formData.delivery_destination}
                    onChange={handleChange}
                    placeholder="横浜物流センター"
                />
            </div>

            <div className="edit-form__actions">
                <button type="button" className="btn btn--secondary" onClick={onCancel} disabled={saving}>
                    キャンセル
                </button>
                <button type="submit" className="btn btn--primary" disabled={saving}>
                    {saving ? '保存中...' : '保存'}
                </button>
            </div>
        </form>
    );
};
