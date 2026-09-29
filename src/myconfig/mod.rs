mod dbconfig;
mod logconfig;
mod jwtconfig;
mod server_config;
use config::{Config, Environment, File};
use once_cell::sync::Lazy;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: server_config::ServerConfig,
    pub database: dbconfig::DatabaseConfig,
    pub jwt: jwtconfig::JwtConfig,
    // pub security: SecurityConfig,
    // pub cors: CorsConfig,
    pub logging: logconfig::LoggingConfig,
}

impl AppConfig {
    pub fn load() -> Result<Self, config::ConfigError> {
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".into());
        let config_dir = std::env::var("CONFIG_DIR").unwrap_or_else(|_| ".".into());

        Config::builder()
            .add_source(File::with_name(&format!("{}/config", config_dir)).required(true))
            .add_source(File::with_name(&format!("{}/config.{}", config_dir, env)).required(false))
            .add_source(Environment::with_prefix("APP").separator("__"))
            .build()?
            .try_deserialize()
    }
    pub fn getjwtconfig(&self)->&jwtconfig::JwtConfig
    {
        &self.jwt
    }
    // pub fn mysql_url(&self) -> &str {
    //     &self.database.url
    // }
    //
    // pub fn jwt_secret_bytes(&self) -> &[u8] {
    //     self.jwt.secret.as_bytes()
    // }
    //
    // pub fn access_token_expire_seconds(&self) -> i64 {
    //     self.jwt.access_token_expire_minutes * 60
    // }
}

pub static CONFIG: Lazy<AppConfig> =
    Lazy::new(|| AppConfig::load().expect("Failed to load config"));

pub fn get_config() -> &'static AppConfig {
    &CONFIG
}
