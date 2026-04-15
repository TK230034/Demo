import apiClient from './client';

export interface OcrResult {
    id: number;
    filename: string;
    file_path: string | null;
    file_size: number | null;
    vehicle_number: string | null;
    pickup_location: string | null;
    delivery_location: string | null;
    delivery_destination: string | null;
    status: 'processing' | 'completed' | 'failed';
    error_message: string | null;
    processing_time: number | null;
    created_at: string;
    updated_at: string;
}

export interface ResultsResponse {
    total: number;
    limit: number;
    offset: number;
    results: OcrResult[];
}

export interface UpdateRequest {
    vehicle_number?: string;
    pickup_location?: string;
    delivery_location?: string;
    delivery_destination?: string;
}

export const uploadFile = async (file: File): Promise<OcrResult> => {
    const formData = new FormData();
    formData.append('file', file);

    const response = await apiClient.post<OcrResult>('/api/upload', formData, {
        headers: {
            'Content-Type': 'multipart/form-data',
        },
    });

    return response.data;
};

export const getResults = async (limit = 10, offset = 0): Promise<ResultsResponse> => {
    const response = await apiClient.get<ResultsResponse>(
        `/api/results?limit=${limit}&offset=${offset}`
    );

    return response.data;
};

export const getResultById = async (id: number): Promise<OcrResult> => {
    const response = await apiClient.get<OcrResult>(`/api/results/${id}`);
    return response.data;
};

export const updateResult = async (id: number, data: UpdateRequest): Promise<OcrResult> => {
    const response = await apiClient.put<OcrResult>(`/api/results/${id}`, data);
    return response.data;
};

export const deleteResult = async (id: number): Promise<void> => {
    await apiClient.delete(`/api/results/${id}`);
};
