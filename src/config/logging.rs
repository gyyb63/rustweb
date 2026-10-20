use serde::Deserialize;
use tracing::Level;
use tracing_subscriber::{fmt,EnvFilter};

#[derive(Debug, Deserialize, Clone)]
pub struct LoggingConfig {
    log_level: String,
    log_format: String,
}

impl LoggingConfig {
    pub fn init(&self)
    {
        let level = self.log_level
        .parse::<Level> ()
        .unwrap_or(Level::INFO);
        let filter = EnvFilter::new(level.to_string());
        if self.log_format == "json" {
            fmt().json().with_env_filter(filter).init();  // ← 这行才真正生效
        } else {
            fmt().with_env_filter(filter).init();         // ← 或这行
        }
    }
}

