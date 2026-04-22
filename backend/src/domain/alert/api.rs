use axum::extract::{State, Json, Path};
use axum::response::IntoResponse;
use crate::state::state::AppState;
use crate::utils::http::ApiResponse;
use super::domain::AlertDomain;
use super::schema::{CreateAlertRuleReq, GetAlertHistoryReq, AlertFeedbackReq};

/// 创建预警规则
pub async fn api_create_alert_rule(
    State(state): State<AppState>,
    Json(req): Json<CreateAlertRuleReq>
) -> impl IntoResponse {
    match state.alert_domain.create_rule(req).await {
        Ok(rule) => ApiResponse {
            code: 200,
            message: None,
            data: Some(rule),
        },
        Err(e) => ApiResponse::<AlertDomain> {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// 获取预警规则列表
pub async fn api_get_alert_rules(State(state): State<AppState>) -> impl IntoResponse {
    let rules = state.alert_domain.get_rules().await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(rules),
    }
}

/// 获取预警历史
pub async fn api_get_alert_history(
    State(state): State<AppState>,
    axum::extract::Query(req): axum::extract::Query<GetAlertHistoryReq>
) -> impl IntoResponse {
    let (alerts, total) = state.alert_domain.get_alert_history(req).await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(serde_json::json!({ "alerts": alerts, "total": total })),
    }
}

/// 处理预警反馈
pub async fn api_handle_alert_feedback(
    State(state): State<AppState>,
    Path(alert_id): Path<String>,
    Json(req): Json<AlertFeedbackReq>
) -> impl IntoResponse {
    match state.alert_domain.handle_feedback(&alert_id, &req.feedback, req.rating).await {
        Ok(()) => ApiResponse {
            code: 200,
            message: Some("Feedback recorded".to_string()),
            data: Some(()),
        },
        Err(e) => ApiResponse::<()> {
            code: 500,
            message: Some(e.to_string()),
            data: None,
        }
    }
}

/// 获取预警统计
pub async fn api_get_alert_stats(State(state): State<AppState>) -> impl IntoResponse {
    let stats = state.alert_domain.get_stats().await;
    ApiResponse {
        code: 200,
        message: None,
        data: Some(stats),
    }
}