use scylla::{Session, SessionBuilder};
use anyhow::Result;
use crate::config::config::ScyllaConfig;

pub struct ScyllaDao {
    pub session: Session,
}

impl ScyllaDao {
    pub async fn new(config: &ScyllaConfig) -> Result<Self> {
        let session: Session = SessionBuilder::new()
            .known_nodes(&config.nodes)
            .build()
            .await?;
        
        Ok(Self { session })
    }
}
