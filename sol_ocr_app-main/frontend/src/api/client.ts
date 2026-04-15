import axios from 'axios';

const apiClient = axios.create({
    baseURL: 'http://localhost:8000', // Rust API
    timeout: 120000,
    headers: {
        'Content-Type': 'application/json',
    },
});

export default apiClient;
