use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_MAX_FAILURES: i64 = 5;
const DEFAULT_LOCK_SECONDS: i64 = 300;

struct Record {
    failures: i64,
    lock_until: i64,
}

pub struct LoginRateLimiter {
    max_failures: i64,
    lock_seconds: i64,
    records: Mutex<HashMap<String, Record>>,
}

impl LoginRateLimiter {
    pub fn new(max_failures: i64, lock_seconds: i64) -> Self {
        LoginRateLimiter {
            max_failures,
            lock_seconds,
            records: Mutex::new(HashMap::new()),
        }
    }

    pub fn make_key(username: &str, ip: &str) -> String {
        format!("{}|{}", ip, username)
    }

    fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }

    /// 返回 (是否锁定, 剩余秒数)；未触发锁定时保留失败计数不清空。
    pub fn is_locked(&self, key: &str) -> (bool, i64) {
        let mut records = self.records.lock().unwrap();
        let Some(rec) = records.get(key) else {
            return (false, 0);
        };
        if rec.lock_until <= 0 {
            return (false, 0);
        }
        let remain = rec.lock_until - Self::now();
        if remain > 0 {
            return (true, remain);
        }
        records.remove(key);
        (false, 0)
    }

    /// 记录一次失败；达到阈值后进入锁定期。
    pub fn record_failure(&self, key: &str) {
        let mut records = self.records.lock().unwrap();
        let rec = records.entry(key.to_string()).or_insert(Record {
            failures: 0,
            lock_until: 0,
        });
        rec.failures += 1;
        if rec.failures >= self.max_failures {
            rec.lock_until = Self::now() + self.lock_seconds;
            rec.failures = 0;
        }
    }

    /// 登录成功即清除该键的失败记录。
    pub fn record_success(&self, key: &str) {
        self.records.lock().unwrap().remove(key);
    }

    /// 清空全部记录（测试隔离用）。
    pub fn clear(&self) {
        self.records.lock().unwrap().clear();
    }
}

pub static LOGIN_LIMITER: Lazy<LoginRateLimiter> =
    Lazy::new(|| LoginRateLimiter::new(DEFAULT_MAX_FAILURES, DEFAULT_LOCK_SECONDS));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_after_max_failures() {
        let limiter = LoginRateLimiter::new(3, 300);
        let key = LoginRateLimiter::make_key("admin", "1.1.1.1");
        assert!(!limiter.is_locked(&key).0);
        limiter.record_failure(&key);
        limiter.record_failure(&key);
        assert!(!limiter.is_locked(&key).0);
        limiter.record_failure(&key);
        assert!(limiter.is_locked(&key).0);
        limiter.record_success(&key);
        assert!(!limiter.is_locked(&key).0);
    }
}