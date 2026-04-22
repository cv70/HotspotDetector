use axum::extract::{State, Path, Query};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use crate::utils::http::ApiResponse;
use super::domain::TrendDomain;
use super::schema::{GetTrendReq, CompareTopicsReq};

/// 获取话题趋势
pub async fn api_get_trend(
    State(state): State<AppState>,
    Path(topic_id): Path<String>
) -> impl IntoResponse {
    let trend = state.trend_domain.get_trend(GetTrendReq {
        topic_id,
        granularity: None,
        start_time: None,
        end_time: None,
    }).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(trend),
    }
}

/// 多话题对比
pub async fn api_compare_topics(
    State(state): State<AppState>,
    Json(req): Json<CompareTopicsReq>
) -> impl IntoResponse {
    let trends = state.trend_domain.compare_topics(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(trends),
    }
}

/// 热点预测
pub async fn api_predict_hotspot(
    State(state): State<AppState>,
    Path(topic_id): Path<String>
) -> impl IntoResponse {
    let prediction = state.trend_domain.predict(&topic_id).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(prediction),
    }
}