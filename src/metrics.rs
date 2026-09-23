use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

#[derive(Debug, Default, Clone)]
pub struct EndpointMetrics {
    pub count: u64,
    pub total_latency: Duration,
    pub error_count: u64,
}

#[derive(Clone)]
pub struct MetricsRegistry {
    inner: Arc<RwLock<HashMap<String, EndpointMetrics>>>,
    started: Instant,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            started: Instant::now(),
        }
    }

    pub async fn record(&self, method: &str, uri: &str, latency: std::time::Duration, status: axum::http::StatusCode) {
        let key = format!("{} {}", method, uri);
        let mut guard = self.inner.write().await;
        let entry = guard.entry(key).or_default();
        entry.count += 1;
        entry.total_latency += latency;
        if status.is_client_error() || status.is_server_error() {
            entry.error_count += 1;
        }
    }

    pub async fn snapshot(&self) -> serde_json::Value {
        let guard = self.inner.read().await;
        let mut total: u64 = 0;
        let mut endpoints = Vec::new();
        
        for (key, m) in guard.iter() {
            total += m.count;
            let avg_ms = if m.count > 0 {
                m.total_latency.as_millis() as f64 / m.count as f64
            } else { 0.0 };
            endpoints.push(serde_json::json!({
                "endpoint": key,
                "count": m.count,
                "avg_ms": avg_ms,
                "error_count": m.error_count,
            }));
        }
        
        serde_json::json!({
            "uptime_seconds": self.started.elapsed().as_secs_f64(),
            "requests_total": total,
            "endpoints": endpoints,
        })
    }

    pub async fn clear(&self) {
        self.inner.write().await.clear();
    }
}

impl Default for MetricsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

lazy_static::lazy_static! {
    pub static ref METRICS: MetricsRegistry = MetricsRegistry::new();
}

pub async fn record(method: &str, uri: &str, latency: std::time::Duration, status: axum::http::StatusCode) {
    METRICS.record(method, uri, latency, status).await;
}

pub async fn snapshot() -> serde_json::Value {
    METRICS.snapshot().await
}