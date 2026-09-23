use axum::{
    extract::{ConnectInfo, Request},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use crate::myconfig::get_config;

#[derive(Clone)]
struct RateLimitEntry {
    count: u32,
    locked_until: Option<Instant>,
}

#[derive(Clone)]
pub struct RateLimiter {
    inner: Arc<RwLock<HashMap<String, RateLimitEntry>>>,
    max_failures: u32,
    lockout_duration: Duration,
}

impl RateLimiter {
    pub fn new() -> Self {
        let cfg = get_config();
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            max_failures: cfg.security.login_max_failures,
            lockout_duration: Duration::from_secs(cfg.security.login_lockout_seconds),
        }
    }

    fn make_key(username: &str, ip: SocketAddr) -> String {
        format!("{}:{}", ip, username)
    }

    pub async fn is_locked(&self, username: &str, ip: SocketAddr) -> (bool, u64) {
        let key = Self::make_key(username, ip);
        let guard = self.inner.read().await;
        if let Some(entry) = guard.get(&key) {
            if let Some(locked_until) = entry.locked_until {
                if Instant::now() < locked_until {
                    let remaining = locked_until.duration_since(Instant::now()).as_secs();
                    return (true, remaining);
                }
            }
        }
        (false, 0)
    }

    pub async fn record_failure(&self, username: &str, ip: SocketAddr) {
        let key = Self::make_key(username, ip);
        let mut guard = self.inner.write().await;
        let entry = guard.entry(key).or_insert(RateLimitEntry { count: 0, locked_until: None });
        entry.count += 1;
        if entry.count >= self.max_failures {
            entry.locked_until = Some(Instant::now() + self.lockout_duration);
            entry.count = 0;
        }
    }

    pub async fn record_success(&self, username: &str, ip: SocketAddr) {
        let key = Self::make_key(username, ip);
        let mut guard = self.inner.write().await;
        guard.remove(&key);
    }

    pub async fn clear(&self) {
        self.inner.write().await.clear();
    }
}

lazy_static::lazy_static! {
    static ref LOGIN_RATE_LIMITER: RateLimiter = RateLimiter::new();
}

pub async fn login_rate_limit(
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    mut request: Request,
    next: Next,
) -> Result<Response, (StatusCode, String)> {
    let (username, password) = extract_credentials(&request).await?;
    
    let (locked, remain) = LOGIN_RATE_LIMITER.is_locked(&username, ip).await;
    if locked {
        return Err((StatusCode::TOO_MANY_REQUESTS, format!("登录失败次数过多，请 {} 秒后再试", remain)));
    }

    let response = next.run(request).await;
    
    if response.status() == 401 {
        LOGIN_RATE_LIMITER.record_failure(&username, ip).await;
    } else if response.status().is_success() {
        LOGIN_RATE_LIMITER.record_success(&username, ip).await;
    }

    Ok(response)
}

async fn extract_credentials(request: &Request) -> Result<(String, String), (axum::http::StatusCode, String)> {
    let content_type = request.headers().get("content-type").and_then(|v| v.to_str().ok());
    
    if content_type.map(|c| c.contains("application/json")).unwrap_or(false) {
        let body = axum::body::to_bytes(request.body_mut(), usize::MAX).await.map_err(|_| (StatusCode::BAD_REQUEST, "Failed to read body".into()))?;
        let json: serde_json::Value = serde_json::from_slice(&body).map_err(|_| (StatusCode::BAD_REQUEST, "Invalid JSON".into()))?;
        let username = json.get("username").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let password = json.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
        Ok((username, password))
    } else {
        Err((axum::http::StatusCode::BAD_REQUEST, "Content-Type must be application/json".into()))
    }
}