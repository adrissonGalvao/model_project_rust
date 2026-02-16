use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

pub struct PostgresRepository {
    pub pool: Pool<Postgres>,
}

impl PostgresRepository {
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }

    pub async fn make_connection_db(
        url: &str,
        user: &str,
        password: &str,
    ) -> Result<Pool<Postgres>, sqlx::Error> {
        let db_uri = format!("postgres://{user}:{password}@{url}");
        PgPoolOptions::new()
            .max_connections(5)
            .connect(&db_uri)
            .await
    }
}

mod health_impl;
