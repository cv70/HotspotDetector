use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trend {
    pub topic_id: String,
    pub trend_type: String,
    pub data_points: Vec<DataPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataPoint {
    pub timestamp: DateTime<Utc>,
    pub hotness: f64,
    pub mentions: i64,
    pub positive_rate: f32,
}

#[derive(Debug, Deserialize)]
pub struct GetTrendReq {
    pub topic_id: String,
    pub granularity: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CompareTopicsReq {
    pub topic_ids: Vec<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub granularity: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Prediction {
    pub topic_id: String,
    pub predicted_hotness: f64,
    pub confidence: f32,
    pub peak_time: Option<DateTime<Utc>>,
}