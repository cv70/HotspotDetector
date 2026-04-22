// HotspotDetector Backend in Rust with Axum
mod config;
mod datasource;
mod domain;
mod infra;
mod state;
mod utils;

use std::error::Error;

use crate::config::config::{AppConfig, parse_config_path_from_args};
use crate::domain::topic::api::{
    api_create_topic, api_get_topic, api_get_hotspots, api_search_topics,
};
use crate::domain::trend::api::{
    api_get_trend, api_compare_topics, api_predict_hotspot,
};
use crate::domain::alert::api::{
    api_create_alert_rule, api_get_alert_rules, api_get_alert_history,
    api_handle_alert_feedback, api_get_alert_stats,
};
use crate::domain::source::api::{
    api_list_sources, api_register_source, api_start_collection, api_get_source_stats,
};
use crate::domain::topic::domain::TopicDomain;
use crate::domain::trend::domain::TrendDomain;
use crate::domain::alert::domain::AlertDomain;
use crate::domain::source::domain::SourceDomain;
use crate::infra::registry::Registry;
use crate::state::state::AppState;

use axum::{Router, routing::post, routing::get};

fn api_v1_route() -> Router<AppState> {
    Router::new()
        // Topic API
        .route("/topics", post(api_create_topic))
        .route("/topics/:id", get(api_get_topic))
        .route("/topics/search", post(api_search_topics))
        .route("/topics/hotspots", get(api_get_hotspots))
        // Trend API
        .route("/trends/:topic_id", get(api_get_trend))
        .route("/trends/compare", post(api_compare_topics))
        .route("/trends/:topic_id/predict", get(api_predict_hotspot))
        // Alert API
        .route("/alerts/rules", post(api_create_alert_rule).get(api_get_alert_rules))
        .route("/alerts/history", get(api_get_alert_history))
        .route("/alerts/:alert_id/feedback", post(api_handle_alert_feedback))
        .route("/alerts/stats", get(api_get_alert_stats))
        // Source API
        .route("/sources", get(api_list_sources))
        .route("/sources/register", post(api_register_source))
        .route("/sources/:id/collect", post(api_start_collection))
        .route("/sources/:id/stats", get(api_get_source_stats))
}

fn app_route() -> Router<AppState> {
    Router::new().nest("/api/v1", api_v1_route())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Load configuration
    let config = match parse_config_path_from_args(std::env::args()) {
        Some(config_path) => AppConfig::load_from_path(&config_path)?,
        None => AppConfig::load()?,
    };

    // Initialize infrastructure registry
    let registry = Registry::new(&config).await?;

    // Create domain instances
    let topic_domain = TopicDomain::new(&registry);
    let trend_domain = TrendDomain::new(&registry);
    let alert_domain = AlertDomain::new(&registry);
    let source_domain = SourceDomain::new(&registry);

    let app_state = AppState {
        topic_domain,
        trend_domain,
        alert_domain,
        source_domain,
    };

    // Create Axum router with basic routes
    let app = app_route().with_state(app_state);

    // Run the server
    let addr = format!("{}:{}", config.server.host, config.server.port);
    println!("Starting server on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
