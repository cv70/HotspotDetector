use std::sync::Arc;
use anyhow::Result;
use crate::datasource::{dbdao::dao::DBDao, scylladao::dao::ScyllaDao, vectordao::dao::VectorDao};
use crate::infra::registry::Registry;
use super::schema::{CreateTopicReq, Topic, GetTopicReq, SearchTopicReq, GetHotspotsReq};
use sqlx::Row;

#[derive(Clone)]
pub struct TopicDomain {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
    pub vector_dao: Arc<VectorDao>,
}

impl TopicDomain {
    pub fn new(r: &Registry) -> Self {
        Self {
            db_dao: r.db_dao.clone(),
            scylla_dao: r.scylla_dao.clone(),
            vector_dao: r.vector_dao.clone(),
        }
    }

    pub async fn create_topic(&self, req: CreateTopicReq) -> Result<Topic> {
        let topic_id = uuid::Uuid::new_v4().to_string();
        let row = sqlx::query(
            r#"
            INSERT INTO topics (id, title, description, keywords, category_id, tags, status)
            VALUES ($1, $2, $3, $4, $5, $6, 'active')
            RETURNING id, title, description, category_id, tags, keywords, status, hotness, sentiment_score, created_at, updated_at
            "#,
        )
        .bind(&topic_id)
        .bind(&req.title)
        .bind(&req.description)
        .bind(&req.keywords)
        .bind(&req.category)
        .bind(&req.tags)
        .fetch_one(&self.db_dao.db)
        .await?;

        Ok(Topic {
            id: row.get("id"),
            title: row.get("title"),
            description: row.get("description"),
            category_id: row.get("category_id"),
            tags: row.get("tags"),
            keywords: row.get("keywords"),
            status: row.get("status"),
            hotness: row.get("hotness"),
            sentiment_score: row.get("sentiment_score"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn get_topic(&self, req: GetTopicReq) -> Option<Topic> {
        let row = sqlx::query(
            r#"
            SELECT id, title, description, category_id, tags, keywords, status, hotness, sentiment_score, created_at, updated_at
            FROM topics
            WHERE id = $1
            "#,
        )
        .bind(&req.id)
        .fetch_optional(&self.db_dao.db)
        .await
        .ok()??;

        Some(Topic {
            id: row.get("id"),
            title: row.get("title"),
            description: row.get("description"),
            category_id: row.get("category_id"),
            tags: row.get("tags"),
            keywords: row.get("keywords"),
            status: row.get("status"),
            hotness: row.get("hotness"),
            sentiment_score: row.get("sentiment_score"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
        })
    }

    pub async fn search_topics(&self, req: SearchTopicReq) -> (Vec<Topic>, i64) {
        let limit = req.limit.unwrap_or(20).max(1).min(100);
        let offset = (req.page.unwrap_or(1).max(1) - 1) * limit;

        let rows = sqlx::query(
            r#"
            SELECT id, title, description, category_id, tags, keywords, status, hotness, sentiment_score, created_at, updated_at
            FROM topics
            WHERE ($1::text IS NULL OR title ILIKE '%' || $1 || '%')
              AND ($2::text IS NULL OR category_id = $2)
              AND ($3::text IS NULL OR status = $3)
            ORDER BY hotness DESC
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(&req.query)
        .bind(&req.category)
        .bind(&req.status)
        .bind(limit as i64)
        .bind(offset as i64)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => {
                let topics = rows
                    .into_iter()
                    .map(|row| Topic {
                        id: row.get("id"),
                        title: row.get("title"),
                        description: row.get("description"),
                        category_id: row.get("category_id"),
                        tags: row.get("tags"),
                        keywords: row.get("keywords"),
                        status: row.get("status"),
                        hotness: row.get("hotness"),
                        sentiment_score: row.get("sentiment_score"),
                        created_at: row.get("created_at"),
                        updated_at: row.get("updated_at"),
                    })
                    .collect::<Vec<_>>();
                let total = topics.len() as i64;
                (topics, total)
            }
            Err(_) => (Vec::new(), 0),
        }
    }

    pub async fn get_hotspots(&self, req: GetHotspotsReq) -> Vec<Topic> {
        let limit = req.limit.unwrap_or(10).max(1).min(50);
        
        let rows = sqlx::query(
            r#"
            SELECT id, title, description, category_id, tags, keywords, status, hotness, sentiment_score, created_at, updated_at
            FROM topics
            WHERE hotness > 50
              AND ($1::text IS NULL OR category_id = $1)
              AND status = 'active'
            ORDER BY hotness DESC
            LIMIT $2
            "#,
        )
        .bind(&req.category)
        .bind(limit as i64)
        .fetch_all(&self.db_dao.db)
        .await;

        match rows {
            Ok(rows) => {
                rows
                    .into_iter()
                    .map(|row| Topic {
                        id: row.get("id"),
                        title: row.get("title"),
                        description: row.get("description"),
                        category_id: row.get("category_id"),
                        tags: row.get("tags"),
                        keywords: row.get("keywords"),
                        status: row.get("status"),
                        hotness: row.get("hotness"),
                        sentiment_score: row.get("sentiment_score"),
                        created_at: row.get("created_at"),
                        updated_at: row.get("updated_at"),
                    })
                    .collect::<Vec<_>>()
            }
            Err(_) => Vec::new(),
        }
    }
}
