mod domain;
mod infra;
mod use_cases;

use crate::infra::api::create_router;
use crate::infra::config::AppConfig;
use crate::infra::persistence::PostgresRepository;
use crate::use_cases::check_health::CheckHealthUseCase;
use std::{net::SocketAddr, sync::Arc};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let config = Arc::new(AppConfig::load());

    let addr = SocketAddr::from(([127, 0, 0, 1], config.port));
    let listner = tokio::net::TcpListener::bind(addr).await?;

    let pool = PostgresRepository::make_connection_db(
        &config.database_url,
        &config.database_user,
        &config.database_password,
    )
    .await?;

    let repository = Arc::new(PostgresRepository::new(pool));

    let health_uc = Arc::new(CheckHealthUseCase::new(repository.clone()));

    let app = create_router(health_uc);

    axum::serve(listner, app).await?;

    Ok(())
}
