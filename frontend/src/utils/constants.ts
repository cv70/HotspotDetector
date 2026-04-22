export const ALERT_LEVELS = {
  info: { label: '信息', color: '#1890ff' },
  warning: { label: '警告', color: '#faad14' },
  critical: { label: '严重', color: '#ff4d4f' },
} as const;

export const TREND_TYPES = {
  rising: { label: '上升', color: '#52c41a' },
  stable: { label: '稳定', color: '#1890ff' },
  falling: { label: '下降', color: '#ff4d4f' },
} as const;

export const SOURCE_TYPES = {
  social: { label: '社交媒体' },
  qa: { label: '问答社区' },
  video: { label: '视频平台' },
  news: { label: '新闻资讯' },
} as const;
