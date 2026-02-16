use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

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
