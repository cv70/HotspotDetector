use std::sync::Arc;
use anyhow::Result;
use sqlx::Row;
use crate::datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao};
use crate::infra::registry::Registry;
use super::schema::{Source, RegisterSourceReq, SourceStats, CollectionStatus};

#[derive(Clone)]
pub struct SourceDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
}

impl SourceDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
        }
    }

    pub async fn list_sources(&self) -> Vec<Source> {
        let rows = sqlx::query(
            r#"
            SELECT id, name, type, enabled, config, status, last_collected_at, created_at
            FROM sources
            ORDER BY created_at DESC
            "#,
        )
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => rows
                .into_iter()
                .map(|row| Source {
                    id: row.get("id"),
                    name: row.get("name"),
                    source_type: row.get("type"),
                    enabled: row.get("enabled"),
                    config: row.get("config"),
                    status: row.get("status"),
                    last_collected_at: row.get("last_collected_at"),
                    created_at: row.get("created_at"),
                })
                .collect(),
            Err(_) => Vec::new(),
        }
    }

    pub async fn register_source(&self, req: RegisterSourceReq) -> Result<Source> {
        let source_id = uuid::Uuid::new_v4().to_string();
        let row = sqlx::query(
            r#"
            INSERT INTO sources (id, name, type, enabled, config, status)
            VALUES ($1, $2, $3, true, $4, 'idle')
            RETURNING id, name, type, enabled, config, status, last_collected_at, created_at
            "#,
        )
        .bind(&source_id)
        .bind(&req.name)
        .bind(&req.source_type)
        .bind(&req.config)
        .fetch_one(&self.db_dao.db)
        .await?;

        Ok(Source {
            id: row.get("id"),
            name: row.get("name"),
            source_type: row.get("type"),
            enabled: row.get("enabled"),
            config: row.get("config"),
            status: row.get("status"),
            last_collected_at: row.get("last_collected_at"),
            created_at: row.get("created_at"),
        })
    }

    pub async fn get_source(&self, source_id: &str) -> Option<Source> {
        let row = sqlx::query(
            r#"
            SELECT id, name, type, enabled, config, status, last_collected_at, created_at
            FROM sources
            WHERE id = $1
            "#,
        )
        .bind(source_id)
        .fetch_optional(&self.db_dao.db)
        .await
        .ok()??;

        Some(Source {
            id: row.get("id"),
            name: row.get("name"),
            source_type: row.get("type"),
            enabled: row.get("enabled"),
            config: row.get("config"),
            status: row.get("status"),
            last_collected_at: row.get("last_collected_at"),
            created_at: row.get("created_at"),
        })
    }

    pub async fn get_source_stats(&self, source_id: &str) -> Option<SourceStats> {
        let total: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM collection_records
            WHERE source_id = $1 AND status = 'success'
            "#,
        )
        .bind(source_id)
        .fetch_one(&self.db_dao.db)
        .await
        .ok()?;

        Some(SourceStats {
            source_id: source_id.to_string(),
            total_collected: total,
            today_collected: 0,
            success_rate: 0.95,
            avg_latency: 2.5,
        })
    }

    pub async fn start_collection(&self, source_id: &str) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE sources SET status = 'collecting' WHERE id = $1
            "#,
        )
        .bind(source_id)
        .execute(&self.db_dao.db)
        .await?;

        Ok(())
    }

    pub async fn stop_collection(&self, source_id: &str) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE sources SET status = 'idle' WHERE id = $1
            "#,
        )
        .bind(source_id)
        .execute(&self.db_dao.db)
        .await?;

        Ok(())
    }
}