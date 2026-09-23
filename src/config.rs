use config::{Config, Environment, File};
use once_cell::sync::Lazy;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    #[serde(default)]
    pub workers: usize,
}

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    #[serde(default = "default_max_conn")]
    pub max_connections: u32,
    #[serde(default = "default_min_conn")]
    pub min_connections: u32,
    #[serde(default = "default_connect_timeout")]
    pub connect_timeout_sec: u64,
    #[serde(default = "default_idle_timeout")]
    pub idle_timeout_sec: u64,
    #[serde(default = "default_max_lifetime")]
    pub max_lifetime_sec: u64,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

fn default_max_conn() -> u32 { 20 }
fn default_min_conn() -> u32 { 5 }
fn default_connect_timeout() -> u64 { 10 }
fn default_idle_timeout() -> u64 { 600 }
fn default_max_lifetime() -> u64 { 1800 }
fn default_log_level() -> String { "debug".into() }

#[derive(Debug, Deserialize, Clone)]
pub struct JwtConfig {
    pub secret: String,
    #[serde(default = "default_algorithm")]
    pub algorithm: String,
    pub access_token_expire_minutes: i64,
    pub refresh_token_expire_minutes: i64,
}
fn default_algorithm() -> String { "HS256".into() }

#[derive(Debug, Deserialize, Clone)]
pub struct SecurityConfig {
    #[serde(default = "default_login_failures")]
    pub login_max_failures: u32,
    #[serde(default = "default_lockout_sec")]
    pub login_lockout_seconds: u64,
    #[serde(default = "default_perm_cache_ttl")]
    pub permission_cache_ttl_sec: u64,
    #[serde(default = "default_perm_cache_size")]
    pub permission_cache_max_size: usize,
    #[serde(default = "default_bcrypt_cost")]
    pub bcrypt_cost: u32,
}
fn default_login_failures() -> u32 { 5 }
fn default_lockout_sec() -> u64 { 300 }
fn default_perm_cache_ttl() -> u64 { 60 }
fn default_perm_cache_size() -> usize { 10000 }
fn default_bcrypt_cost() -> u32 { 12 }

#[derive(Debug, Deserialize, Clone)]
pub struct CorsConfig {
    #[serde(default = "default_allow_origins")]
    pub allow_origins: Vec<String>,
    #[serde(default = "default_allow_methods")]
    pub allow_methods: Vec<String>,
    #[serde(default = "default_allow_headers")]
    pub allow_headers: Vec<String>,
    #[serde(default = "default_max_age")]
    pub max_age_sec: u64,
}
fn default_allow_origins() -> Vec<String> { vec!["*".into()] }
fn default_allow_methods() -> Vec<String> { vec!["GET".into(), "POST".into(), "PUT".into(), "DELETE".into(), "OPTIONS".into(), "PATCH".into()] }
fn default_allow_headers() -> Vec<String> { vec!["*".into()] }
fn default_max_age() -> u64 { 86400 }

#[derive(Debug, Deserialize, Clone)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level_str")]
    pub level: String,
    #[serde(default = "default_log_format")]
    pub format: String,
}
fn default_log_level_str() -> String { "info".into() }
fn default_log_format() -> String { "json".into() }

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub jwt: JwtConfig,
    pub security: SecurityConfig,
    pub cors: CorsConfig,
    pub logging: LoggingConfig,
}

impl AppConfig {
    pub fn load() -> Result<Self, config::ConfigError> {
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".into());
        let config_dir = std::env::var("CONFIG_DIR").unwrap_or_else(|_| "config".into());

        Config::builder()
            .add_source(File::with_name(&format!("{}/config", config_dir)).required(true))
            .add_source(File::with_name(&format!("{}/config.{}", config_dir, env)).required(false))
            .add_source(Environment::with_prefix("APP").separator("__"))
            .build()?
            .try_deserialize()
    }
}

pub static CONFIG: Lazy<AppConfig> = Lazy::new(|| {
    AppConfig::load().expect("Failed to load config")
});

pub fn get_config() -> &'static AppConfig {
    &CONFIG
}