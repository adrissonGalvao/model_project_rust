use async_trait::async_trait;

use crate::domain::health::HealthRepository;

use super::PostgresRepository;

#[async_trait]
impl HealthRepository for PostgresRepository {
    async fn check_connection(&self) -> bool {
        sqlx::query("SELECT 3").fetch_one(&self.pool).await.is_ok()
    }
}
