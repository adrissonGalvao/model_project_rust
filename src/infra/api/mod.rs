use crate::use_cases::check_health::CheckHealthUseCase;
use axum::{Router, routing::get};
use std::sync::Arc;

pub fn create_router(health_uc: Arc<CheckHealthUseCase>) -> Router {
    Router::new()
        .route("/health", get(health_handler::health_check))
        .with_state(health_uc)
}

mod health_handler;
