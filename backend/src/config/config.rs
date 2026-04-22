use anyhow::Result;
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub scylla: ScyllaConfig,
    pub qdrant: QdrantConfig,
    pub collection: CollectionConfig,
    pub alert: AlertConfig,
    pub rate_limit: RateLimitConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ScyllaConfig {
    pub nodes: Vec<String>,
    pub keyspace: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct QdrantConfig {
    pub url: String,
    pub collection_name: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct CollectionConfig {
    pub topics: TopicCollectionConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct TopicCollectionConfig {
    pub vector_size: u64,
    pub distance: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AlertConfig {
    pub channels: AlertChannelsConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AlertChannelsConfig {
    pub email: EmailConfig,
    pub dingtalk: DingTalkConfig,
}

#[derive(Debug, Deserialize, Clone)]
pub struct EmailConfig {
    pub enabled: bool,
    pub smtp_host: String,
    pub smtp_port: u16,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DingTalkConfig {
    pub enabled: bool,
    pub webhook_url: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct RateLimitConfig {
    pub enabled: bool,
    pub requests_per_minute: u32,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LoggingConfig {
    pub level: String,
    pub format: String,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let config = config::Config::builder()
            .add_source(config::File::with_name("config"))
            .add_source(config::Environment::with_prefix("APP"))
            .build()?;
        let app_config: AppConfig = config.try_deserialize()?;
        Ok(app_config)
    }

    pub fn load_from_path<P: AsRef<Path>>(path: P) -> Result<Self> {
        let config = config::Config::builder()
            .add_source(config::File::from(path.as_ref()))
            .add_source(config::Environment::with_prefix("APP"))
            .build()?;
        let app_config: AppConfig = config.try_deserialize()?;
        Ok(app_config)
    }
}

pub fn parse_config_path_from_args(args: std::env::Args) -> Option<String> {
    let mut args = args.skip(1);
    match args.next() {
        Some(arg) if arg == "--config" => args.next(),
        _ => None,
    }
}
