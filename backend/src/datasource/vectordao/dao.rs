use qdrant_client::Qdrant;
use anyhow::Result;
use crate::config::config::QdrantConfig;

pub struct VectorDao {
    pub client: Qdrant,
}

impl VectorDao {
    pub async fn new(config: &QdrantConfig) -> Result<Self> {
        let client = Qdrant::from_url(&config.url).build()?;
        Ok(Self { client })
    }
}
