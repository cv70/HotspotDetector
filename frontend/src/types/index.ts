export interface Topic {
  id: string;
  title: string;
  description?: string;
  category_id?: string;
  tags?: string[];
  keywords?: string[];
  status: string;
  hotness: number;
  sentiment_score: number;
  created_at: string;
  updated_at: string;
}

export interface AlertRule {
  id: string;
  name: string;
  rule_type: string;
  conditions: any;
  channels: string[];
  enabled: boolean;
  created_at: string;
}

export interface Alert {
  id: string;
  rule_id: string;
  topic_id: string;
  level: string;
  status: string;
  triggered_at: string;
}

export interface Source {
  id: string;
  name: string;
  source_type: string;
  enabled: boolean;
  status: string;
  last_collected_at?: string;
}

export interface Trend {
  topic_id: string;
  trend_type: string;
  data_points: DataPoint[];
}

export interface DataPoint {
  timestamp: string;
  hotness: number;
  mentions: number;
  positive_rate: number;
}

export interface ApiResponse<T> {
  code: number;
  message?: string;
  data?: T;
}