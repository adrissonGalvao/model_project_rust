use dotenv::dotenv;
use std::env;
pub struct AppConfig {
    pub port: u16,
    pub database_url: String,
    pub database_user: String,
    pub database_password: String,
}

impl AppConfig {
    pub fn load() -> Self {
        dotenv().ok();

        Self {
            port: env::var("PORT")
                .unwrap_or_else(|_| "9000".to_string())
                .parse()
                .expect("PORT is required"),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL is required"),
            database_user: env::var("DATABASE_USER").expect("DATABASE_USER is required"),
            database_password: env::var("DATABASE_PASSWORD")
                .expect("DATABASE_PASSWORD is required"),
        }
    }
}
