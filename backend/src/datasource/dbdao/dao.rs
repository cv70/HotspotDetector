use sqlx::PgPool;
use anyhow::Result;
use crate::config::config::DatabaseConfig;

pub struct DBDao {
    pub db: PgPool,
}

impl DBDao {
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let pool = PgPool::connect(&config.url).await?;
        Ok(Self { db: pool })
    }
}
