use std::sync::Arc;

use crate::domain::health::HealthStatus;
use crate::use_cases::check_health::CheckHealthUseCase;
use axum::{Json, extract::State, http::StatusCode};

pub async fn health_check(
    State(use_case): State<Arc<CheckHealthUseCase>>,
) -> (StatusCode, Json<HealthStatus>) {
    let status = use_case.execute().await;

    let code = if status.database_connected {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };

    (code, Json(status))
}
