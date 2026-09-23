use sea_orm::{Database, DatabaseConnection, DbErr, ConnectOptions};
use sqlx::mysql::{MySqlPool, MySqlPoolOptions};
use std::time::Duration;
use crate::config::get_config;

pub async fn create_pool() -> Result<MySqlPool, sqlx::Error> {
    let cfg = crate::config::get_config();
    let db_cfg = &cfg.database;

    let pool = MySqlPoolOptions::new()
        .max_connections(db_cfg.max_connections)
        .min_connections(db_cfg.min_connections)
        .acquire_timeout(Duration::from_secs(db_cfg.connect_timeout_sec))
        .idle_timeout(Duration::from_secs(db_cfg.idle_timeout_sec))
        .max_lifetime(Duration::from_secs(db_cfg.max_lifetime_sec))
        .connect(&db_cfg.url)
        .await?;

    tracing::info!("Database pool created: max={}, min={}", db_cfg.max_connections, db_cfg.min_connections);
    Ok(pool)
}

pub async fn create_sea_orm_conn() -> Result<DatabaseConnection, DbErr> {
    let cfg = crate::config::get_config();
    let mut opt = ConnectOptions::new(cfg.database.url.clone());
    opt.max_connections(cfg.database.max_connections)
        .min_connections(cfg.database.min_connections)
        .connect_timeout(std::time::Duration::from_secs(cfg.database.connect_timeout_sec))
        .idle_timeout(std::time::Duration::from_secs(cfg.database.idle_timeout_sec))
        .max_lifetime(std::time::Duration::from_secs(cfg.database.max_lifetime_sec))
        .sqlx_logging(true)
        .sqlx_logging_level(match cfg.database.log_level.as_str() {
            "trace" => tracing::Level::TRACE,
            "debug" => tracing::Level::DEBUG,
            "info" => tracing::Level::INFO,
            "warn" => tracing::Level::WARN,
            "error" => tracing::Level::ERROR,
            _ => tracing::Level::DEBUG,
        });

    let conn = Database::connect(opt).await?;
    tracing::info!("Sea-ORM connection established");
    Ok(conn)
}