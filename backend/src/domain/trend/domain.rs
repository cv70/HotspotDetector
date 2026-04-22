use std::sync::Arc;
use chrono::{Utc, Duration};
use crate::datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao};
use crate::infra::registry::Registry;
use super::schema::{Trend, DataPoint, GetTrendReq, CompareTopicsReq, Prediction};

#[derive(Clone)]
pub struct TrendDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
}

impl TrendDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
        }
    }

    pub async fn get_trend(&self, req: GetTrendReq) -> Trend {
        // 生成模拟趋势数据
        let now = Utc::now();
        let data_points: Vec<DataPoint> = (0..24)
            .map(|i| {
                let ts = now - Duration::hours(i);
                DataPoint {
                    timestamp: ts,
                    hotness: 80.0 - (i as f64 * 2.5) + (rand_random() * 10.0),
                    mentions: 1000 - i * 30,
                    positive_rate: 0.6 + (rand_random() * 0.2 - 0.1),
                }
            })
            .collect();

        let trend_type = if data_points.first().map(|d| d.hotness).unwrap_or(0.0) >
                           data_points.get(1).map(|d| d.hotness).unwrap_or(0.0) {
            "rising".to_string()
        } else {
            "stable".to_string()
        };

        Trend {
            topic_id: req.topic_id,
            trend_type,
            data_points,
        }
    }

    pub async fn compare_topics(&self, req: CompareTopicsReq) -> Vec<Trend> {
        let mut trends = Vec::new();
        for topic_id in req.topic_ids {
            let trend = self.get_trend(GetTrendReq {
                topic_id,
                granularity: req.granularity.clone(),
                start_time: req.start_time,
                end_time: req.end_time,
            }).await;
            trends.push(trend);
        }
        trends
    }

    pub async fn predict(&self, topic_id: &str) -> Prediction {
        Prediction {
            topic_id: topic_id.to_string(),
            predicted_hotness: 85.0 + rand_random() * 10.0,
            confidence: 0.75 + rand_random() * 0.2,
            peak_time: Some(Utc::now() + Duration::hours(12)),
        }
    }
}

fn rand_random() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (ns as f64 / 1_000_000_000.0).fract()
}