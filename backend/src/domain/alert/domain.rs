use std::sync::Arc;
use anyhow::Result;
use sqlx::Row;
use crate::datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao};
use crate::infra::registry::Registry;
use super::schema::{AlertRule, Alert, CreateAlertRuleReq, GetAlertHistoryReq, AlertStats};

#[derive(Clone)]
pub struct AlertDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
}

impl AlertDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
        }
    }

    pub async fn create_rule(&self, req: CreateAlertRuleReq) -> Result<AlertRule> {
        let rule_id = uuid::Uuid::new_v4().to_string();
        let row = sqlx::query(
            r#"
            INSERT INTO alert_rules (id, name, type, conditions, channels, enabled)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id, name, type, conditions, channels, enabled, created_at, updated_at
            "#,
        )
        .bind(&rule_id)
        .bind(&req.name)
        .bind(&req.rule_type)
        .bind(&req.conditions)
        .bind(&req.channels)
        .bind(req.enabled.unwrap_or(true))
        .fetch_one(&self.db_dao.db)
        .await?;

        Ok(AlertRule {
            id: row.get("id"),
            name: row.get("name"),
            user_id: None,
            rule_type: row.get("type"),
            conditions: row.get("conditions"),
            channels: row.get("channels"),
            enabled: row.get("enabled"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn get_rules(&self) -> Vec<AlertRule> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, user_id, type, conditions, channels, enabled, created_at, updated_at
            FROM alert_rules
            WHERE enabled = true
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => rows
                .into_iter()
                .map(|row| AlertRule {
                    id: row.get("id"),
                    name: row.get("name"),
                    user_id: row.get("user_id"),
                    rule_type: row.get("type"),
                    conditions: row.get("conditions"),
                    channels: row.get("channels"),
                    enabled: row.get("enabled"),
                    created_at: row.get("created_at"),
                    updated_at: row.get("updated_at"),
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    pub async fn get_alert_history(&self, req: GetAlertHistoryReq) -> (Vec<Alert>, i64) {
        let limit = req.limit.unwrap_or(20).max(1).min(100) as i64;
        let offset = (req.page.unwrap_or(1).max(1) - 1) as i64 * limit;

        let rows = sqlx::query(
            r#"
            SELECT id, rule_id, user_id, topic_id, level, status, triggered_at, responded_at
            FROM alert_history
            WHERE ($1::text IS NULL OR rule_id = $1)
              AND ($2::text IS NULL OR status = $2)
            ORDER BY triggered_at DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(&req.rule_id)
        .bind(&req.status)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => {
                let alerts: Vec<Alert> = rows
                    .into_iter()
                    .map(|row| Alert {
                        id: row.get("id"),
                        rule_id: row.get("rule_id"),
                        user_id: row.get("user_id"),
                        topic_id: row.get("topic_id"),
                        level: row.get("level"),
                        status: row.get("status"),
                        triggered_at: row.get("triggered_at"),
                        responded_at: row.get("responded_at"),
                    })
                    .collect();
                let total = alerts.len() as i64;
                (alerts, total)
            }
            Err(_) => (Vec::new(), 0),
        }
    }

    pub async fn handle_feedback(&self, alert_id: &str, feedback: &str, rating: Option<u8>) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE alert_history
            SET status = $2, responded_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(alert_id)
        .bind(feedback)
        .execute(&self.db_dao.db)
        .await?;

        Ok(())
    }

    pub async fn get_stats(&self) -> AlertStats {
        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM alert_history")
            .fetch_one(&self.db_dao.db)
            .await
            .unwrap_or(0);

        let valid: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM alert_history WHERE status = 'valid'"
        )
        .fetch_one(&self.db_dao.db)
        .await
        .unwrap_or(0);

        AlertStats {
            total_alerts: total,
            valid_alerts: valid,
            invalid_alerts: total - valid,
            response_rate: if total > 0 { valid as f32 / total as f32 } else { 0.0 },
        }
    }
}