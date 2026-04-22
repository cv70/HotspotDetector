use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Topic {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub tags: Option<Vec<String>>,
    pub keywords: Option<Vec<String>>,
    pub status: String,
    pub hotness: f64,
    pub sentiment_score: f32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTopicReq {
    pub title: String,
    pub description: Option<String>,
    pub keywords: Option<Vec<String>>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub sources: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct GetTopicReq {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct SearchTopicReq {
    pub query: Option<String>,
    pub category: Option<String>,
    pub sources: Option<Vec<String>>,
    pub status: Option<String>,
    pub hotness_min: Option<f64>,
    pub start_time: Option<DateTime<Utc>>,
    pub end_time: Option<DateTime<Utc>>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
    pub sort: Option<String>,
    pub order: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct GetHotspotsReq {
    pub category: Option<String>,
    pub limit: Option<u32>,
    pub window: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SearchTopicRes {
    pub topics: Vec<Topic>,
    pub total: i64,
    pub page: u32,
    pub limit: u32,
}
