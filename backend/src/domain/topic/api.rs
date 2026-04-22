use axum::extract::{State, Json, Path};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use super::schema::{CreateTopicReq, GetTopicReq, SearchTopicReq, GetHotspotsReq, SearchTopicRes};
use crate::utils::http::ApiResponse;
use crate::domain::topic::domain::TopicDomain;

/// 创建话题
pub async fn api_create_topic(State(state): State<AppState>, Json(req): Json<CreateTopicReq>) -> impl IntoResponse {
    match state.topic_domain.create_topic(req).await {
        Ok(topic) => ApiResponse {
            code: 200,
            message: None,
            data: Some(topic),
        },
        Err(e) => ApiResponse::<TopicDomain> {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// 获取话题详情
pub async fn api_get_topic(State(state): State<AppState>, Path(id): Path<String>) -> impl IntoResponse {
    let req = GetTopicReq { id };
    match state.topic_domain.get_topic(req).await {
        Some(topic) => ApiResponse {
            code: 200,
            message: None,
            data: Some(topic),
        },
        None => ApiResponse {
            code: 404,
            message: Some("topic not found".to_string()),
            data: None,
        }
    }
}

/// 搜索话题
pub async fn api_search_topics(State(state): State<AppState>, Json(req): Json<SearchTopicReq>) -> impl IntoResponse {
    let (topics, total) = state.topic_domain.search_topics(req).await;
    let res = SearchTopicRes {
        topics,
        total,
        page: 1,
        limit: 20,
    };
    ApiResponse {
        code: 200,
        message: None,
        data: Some(res),
    }
}

/// 获取热点话题
pub async fn api_get_hotspots(State(state): State<AppState>, axum::extract::Query(req): axum::extract::Query<GetHotspotsReq>) -> impl IntoResponse {
    let topics = state.topic_domain.get_hotspots(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(topics),
    }
}
