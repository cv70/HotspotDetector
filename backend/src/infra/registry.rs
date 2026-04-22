use std::sync::Arc;
use anyhow::Result;
use crate::config::config::AppConfig;
use crate::datasource::dbdao::dao::DBDao;
use crate::datasource::scylladao::dao::ScyllaDao;
use crate::datasource::vectordao::dao::VectorDao;

#[derive(Clone)]
pub struct Registry {
    pub db_dao: Arc<DBDao>,
    pub scylla_dao: Arc<ScyllaDao>,
    pub vector_dao: Arc<VectorDao>,
}

impl Registry {
    pub async fn new(config: &AppConfig) -> Result<Self> {
        let db_dao = Arc::new(DBDao::new(&config.database).await?);
        let scylla_dao = Arc::new(ScyllaDao::new(&config.scylla).await?);
        let vector_dao = Arc::new(VectorDao::new(&config.qdrant).await?);
        
        Ok(Self {
            db_dao,
            scylla_dao,
            vector_dao,
        })
    }
}
