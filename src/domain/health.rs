use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct HealthStatus {
    pub is_online: bool,
    pub database_connected: bool,
}
#[async_trait]
pub trait HealthRepository: Send + Sync {
    async fn check_connection(&self) -> bool;
}
