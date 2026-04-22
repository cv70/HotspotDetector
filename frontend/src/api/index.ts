import axios from 'axios';

const api = axios.create({
  baseURL: '/api/v1',
  timeout: 10000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Response interceptor
api.interceptors.response.use(
  (response) => response.data,
  (error) => {
    console.error('API Error:', error);
    return Promise.reject(error);
  }
);

// Topic API
export const topicApi = {
  create: (data: any) => api.post('/topics', data),
  get: (id: string) => api.get(`/topics/${id}`),
  search: (data: any) => api.post('/topics/search', data),
  hotspots: (params?: any) => api.get('/topics/hotspots', { params }),
};

// Trend API
export const trendApi = {
  get: (topicId: string) => api.get(`/trends/${topicId}`),
  compare: (data: any) => api.post('/trends/compare', data),
  predict: (topicId: string) => api.get(`/trends/${topicId}/predict`),
};

// Alert API
export const alertApi = {
  createRule: (data: any) => api.post('/alerts/rules', data),
  getRules: () => api.get('/alerts/rules'),
  getHistory: (params?: any) => api.get('/alerts/history', { params }),
  feedback: (alertId: string, data: any) => api.post(`/alerts/${alertId}/feedback`, data),
  getStats: () => api.get('/alerts/stats'),
};

// Source API
export const sourceApi = {
  list: () => api.get('/sources'),
  register: (data: any) => api.post('/sources/register', data),
  startCollection: (id: string) => api.post(`/sources/${id}/collect`),
  getStats: (id: string) => api.get(`/sources/${id}/stats`),
};

export default api;