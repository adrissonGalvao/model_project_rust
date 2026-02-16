use crate::domain::health::{HealthRepository, HealthStatus};
use std::sync::Arc;
pub struct CheckHealthUseCase {
    repo: Arc<dyn HealthRepository>,
}

impl CheckHealthUseCase {
    pub fn new(repo: Arc<dyn HealthRepository>) -> Self {
        Self { repo }
    }

    pub async fn execute(&self) -> HealthStatus {
        let is_db_up = self.repo.check_connection().await;

        HealthStatus {
            is_online: true,
            database_connected: is_db_up,
        }
    }
}
