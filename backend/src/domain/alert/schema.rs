use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertRule {
    pub id: String,
    pub name: String,
    pub user_id: Option<String>,
    pub rule_type: String,
    pub conditions: serde_json::Value,
    pub channels: Vec<String>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub rule_id: String,
    pub user_id: Option<String>,
    pub topic_id: String,
    pub level: String,
    pub status: String,
    pub triggered_at: DateTime<Utc>,
    pub responded_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateAlertRuleReq {
    pub name: String,
    pub rule_type: String,
    pub conditions: serde_json::Value,
    pub channels: Vec<String>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct GetAlertHistoryReq {
    pub rule_id: Option<String>,
    pub status: Option<String>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct AlertFeedbackReq {
    pub feedback: String,
    pub reason: Option<String>,
    pub rating: Option<u8>,
}

#[derive(Debug, Serialize)]
pub struct AlertStats {
    pub total_alerts: i64,
    pub valid_alerts: i64,
    pub invalid_alerts: i64,
    pub response_rate: f32,
}