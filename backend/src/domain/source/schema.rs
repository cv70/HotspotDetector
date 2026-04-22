use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub source_type: String,
    pub enabled: bool,
    pub config: Option<serde_json::Value>,
    pub status: String,
    pub last_collected_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterSourceReq {
    pub name: String,
    pub source_type: String,
    pub config: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct SourceStats {
    pub source_id: String,
    pub total_collected: i64,
    pub today_collected: i64,
    pub success_rate: f32,
    pub avg_latency: f32,
}

#[derive(Debug, Serialize)]
pub struct CollectionStatus {
    pub source_id: String,
    pub status: String,
    pub last_collected: Option<DateTime<Utc>>,
    pub data_count: i64,
}