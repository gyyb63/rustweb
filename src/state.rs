use sea_orm::DatabaseConnection;
use sqlx::MySqlPool;
use std::sync::Arc;
use crate::myconfig::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub sqlx_pool: sqlx::MySqlPool,
    pub config: Arc<AppConfig>,
}

impl AppState {
    pub async fn new() -> crate::error::AppResult<Self> {
        let config = Arc::new(crate::myconfig::get_config().clone());
        let db = crate::database::create_sea_orm_conn().await?;
        let sqlx_pool = crate::database::create_pool().await?;
        Ok(Self { db, sqlx_pool, config })
    }
}