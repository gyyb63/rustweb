use once_cell::sync::Lazy;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

pub struct PathStat {
    pub count: i64,
    pub total_ms: f64,
    pub error_count: i64,
}

pub struct MetricsRegistry {
    paths: HashMap<String, PathStat>,
    started: Instant,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        MetricsRegistry {
            paths: HashMap::new(),
            started: Instant::now(),
        }
    }

    pub fn record(&mut self, path: &str, elapsed_ms: f64, status_code: u16) {
        let entry = self
            .paths
            .entry(path.to_string())
            .or_insert(PathStat { count: 0, total_ms: 0.0, error_count: 0 });
        entry.count += 1;
        entry.total_ms += elapsed_ms;
        if status_code >= 400 {
            entry.error_count += 1;
        }
    }

    pub fn snapshot(&self) -> Value {
        let mut total: i64 = 0;
        let mut paths: Vec<Value> = Vec::new();
        let mut keys: Vec<&String> = self.paths.keys().collect();
        keys.sort();
        for k in keys {
            let p = &self.paths[k];
            total += p.count;
            let avg = if p.count > 0 {
                (p.total_ms / p.count as f64 * 1000.0).round() / 1000.0
            } else {
                0.0
            };
            paths.push(json!({"path": k, "count": p.count, "avg_ms": avg, "error_count": p.error_count}));
        }
        let (hits, misses, size) = crate::login::permission_cache::stats();
        let attempts = hits + misses;
        let hit_ratio = if attempts > 0 {
            (hits as f64 / attempts as f64 * 10000.0).round() / 10000.0
        } else {
            0.0
        };
        json!({
            "uptime_seconds": self.started.elapsed().as_secs_f64(),
            "requests_total": total,
            "paths": paths,
            "permission_cache": {"hits": hits, "misses": misses, "size": size, "hit_ratio": hit_ratio},
        })
    }

    pub fn clear(&mut self) {
        self.paths.clear();
    }
}

pub static METRICS: Lazy<Mutex<MetricsRegistry>> = Lazy::new(|| Mutex::new(MetricsRegistry::new()));

pub fn record(path: &str, elapsed_ms: f64, status_code: u16) {
    METRICS.lock().unwrap().record(path, elapsed_ms, status_code);
}

pub fn snapshot() -> Value {
    METRICS.lock().unwrap().snapshot()
}