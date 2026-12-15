//! 配置模块
//!
//! 分层加载：`config.yml.bak` < `config.{APP_ENV}.yml` < 环境变量（`APP__` 前缀，`__` 分隔）。
//! 全局单例通过 `get_config()` 访问。

mod database;
mod jwt;
mod logging;
mod security;
mod server;

use ::config::{Config, ConfigError, Environment, File};
use once_cell::sync::Lazy;
use serde::Deserialize;
use toml;

/// 应用配置根结构
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    /// 服务监听配置
    pub server: server::ServerConfig,
    /// 数据库配置
    pub database: database::DatabaseConfig,
    /// JWT 配置
    pub jwt: jwt::JwtConfig,
    /// 安全配置
    pub security: security::SecurityConfig,
    /// 日志配置
    pub logging: logging::LoggingConfig,
}

impl AppConfig {
    /// 按优先级加载配置
    pub fn load() -> Result<Self, ConfigError> {
        let env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".into());
        let config_dir = std::env::var("CONFIG_DIR").unwrap_or_else(|_| ".".into());

        Config::builder()
            .add_source(File::with_name(&format!("{}/config", config_dir)).required(true))
            .add_source(File::with_name(&format!("{}/config.{}", config_dir, env)).required(false))
            .add_source(Environment::with_prefix("APP").separator("__"))
            .build()?
            .try_deserialize()
    }
    // ///新配置
    // pub fn load1()->Result<Self,toml::de::Error>{
    //     let con=std::fs::read_to_string("config.toml").expect("config.toml配置文件读取失败");
    //     println!("{:#?}",con);
    //     toml::from_str(con.as_str()).map_err(|e|e.into())
    // }
    /// 获取 JWT 配置
    pub fn get_jwt_config(&self) -> &jwt::JwtConfig {
        &self.jwt
    }

    /// 获取安全配置
    pub fn get_security_config(&self) -> &security::SecurityConfig {
        &self.security
    }
}

/// 全局配置单例（首次访问时加载，失败直接 panic）
pub static CONFIG: Lazy<AppConfig> = Lazy::new(|| AppConfig::load().expect("Failed to load config"));

/// 获取全局配置
pub fn get_config() -> &'static AppConfig {
    &CONFIG
}
