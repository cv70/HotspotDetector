use axum::extract::{State, Json, Path};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use crate::utils::http::ApiResponse;
use super::domain::SourceDomain;
use super::schema::RegisterSourceReq;

/// 列出数据源
pub async fn api_list_sources(State(state): State<AppState>) -> impl IntoResponse {
    let sources = state.source_domain.list_sources().await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(sources),
    }
}

/// 注册数据源
pub async fn api_register_source(
    State(state): State<AppState>,
    Json(req): Json<RegisterSourceReq>
) -> impl IntoResponse {
    match state.source_domain.register_source(req).await {
        Ok(source) => ApiResponse {
            code: 200,
            message: None,
            data: Some(source),
        },
        Err(e) => ApiResponse::<SourceDomain> {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// 启动采集任务
pub async fn api_start_collection(
    State(state): State<AppState>,
    Path(id): Path<String>
) -> impl IntoResponse {
    match state.source_domain.start_collection(&id).await {
        Ok(()) => ApiResponse {
            code: 200,
            message: Some("Collection started".to_string()),
            data: Some(()),
        },
        Err(e) => ApiResponse::<()> {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// 获取数据源统计
pub async fn api_get_source_stats(
    State(state): State<AppState>,
    Path(id): Path<String>
) -> impl IntoResponse {
    match state.source_domain.get_source_stats(&id).await {
        Some(stats) => ApiResponse {
            code: 200,
            message: None,
            data: Some(stats),
        },
        None => ApiResponse {
            code: 404,
            message: Some("Source not found".to_string()),
            data: None,
        }
    }
}