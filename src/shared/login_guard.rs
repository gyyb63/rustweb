//! 登录失败频控
//!
//! 按用户名统计连续失败次数，达到阈值后锁定一段时间，用于抑制在线暴力破解。
//! 实现为进程内状态：单实例部署即可生效，多实例部署需迁移到 Redis 等共享存储。
//!
//! 说明：
//! - 键为归一化后的用户名（去空白 + 小写），与 MySQL 大小写不敏感排序规则保持一致；
//! - 登录成功后立即清除失败记录；
//! - 锁定到期后自动清除记录，重新计数；
//! - 记录数超过上限时做一次惰性清理，避免恶意用户名撑爆内存。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

/// 内存中最多保留的失败记录条数
const MAX_TRACKED_KEYS: usize = 10_000;

/// 单个账号的失败记录
#[derive(Debug, Clone)]
struct FailureRecord {
    /// 连续失败次数
    failures: u32,
    /// 最近一次失败时间
    last_failure: Instant,
    /// 锁定截止时间；`None` 表示未锁定
    locked_until: Option<Instant>,
}

/// 登录失败计数器（进程内、可克隆共享）
#[derive(Clone)]
pub struct LoginGuard {
    inner: Arc<Mutex<HashMap<String, FailureRecord>>>,
    /// 触发锁定所需的连续失败次数
    max_failures: u32,
    /// 锁定时长
    lockout: Duration,
}

impl LoginGuard {
    /// 创建登录频控实例
    /// - max_failures: 连续失败阈值（小于 1 时按 1 处理）
    /// - lockout_seconds: 锁定时长秒数（小于 1 时按 1 秒处理）
    pub fn new(max_failures: u32, lockout_seconds: u64) -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
            max_failures: max_failures.max(1),
            lockout: Duration::from_secs(lockout_seconds.max(1)),
        }
    }

    /// 查询账号剩余锁定时间
    /// - 返回: `Some(剩余秒数)` 表示仍在锁定期；`None` 表示可继续尝试
    pub async fn retry_after(&self, key: &str) -> Option<u64> {
        let mut map = self.inner.lock().await;
        let now = Instant::now();

        let locked_until = match map.get(key) {
            Some(record) => record.locked_until,
            None => return None,
        };

        match locked_until {
            Some(until) if until > now => Some((until - now).as_secs().max(1)),
            // 锁定已到期：清除记录，允许重新尝试
            Some(_) => {
                map.remove(key);
                None
            }
            None => None,
        }
    }

    /// 记录一次登录失败
    /// - 返回: `true` 表示本次失败已触发锁定
    pub async fn record_failure(&self, key: &str) -> bool {
        let mut map = self.inner.lock().await;
        let now = Instant::now();

        // 惰性清理：只保留仍在锁定中或最近仍在统计窗口内的记录
        if map.len() >= MAX_TRACKED_KEYS {
            map.retain(|_, record| {
                record.locked_until.map(|until| until > now).unwrap_or(false)
                    || now.duration_since(record.last_failure) < self.lockout
            });
        }

        let record = map
            .entry(key.to_string())
            .or_insert_with(|| FailureRecord {
                failures: 0,
                last_failure: now,
                locked_until: None,
            });

        // 距上次失败已超过统计窗口：重新计数，避免把很久以前的失败累计进来
        if now.duration_since(record.last_failure) >= self.lockout {
            record.failures = 0;
        }

        record.failures = record.failures.saturating_add(1);
        record.last_failure = now;

        if record.failures >= self.max_failures {
            record.failures = 0;
            record.locked_until = Some(now + self.lockout);
            true
        } else {
            false
        }
    }

    /// 登录成功后清除该账号的失败记录
    pub async fn record_success(&self, key: &str) {
        self.inner.lock().await.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn locks_after_threshold() {
        let guard = LoginGuard::new(3, 60);
        assert_eq!(guard.retry_after("admin").await, None);
        assert!(!guard.record_failure("admin").await);
        assert!(!guard.record_failure("admin").await);
        assert!(guard.record_failure("admin").await);

        let retry = guard.retry_after("admin").await.expect("应处于锁定状态");
        assert!((1..=60).contains(&retry));
    }

    #[tokio::test]
    async fn success_clears_failures() {
        let guard = LoginGuard::new(2, 60);
        assert!(!guard.record_failure("admin").await);
        guard.record_success("admin").await;
        assert!(!guard.record_failure("admin").await);
        assert!(guard.record_failure("admin").await);
    }

    #[tokio::test]
    async fn different_keys_are_isolated() {
        let guard = LoginGuard::new(2, 60);
        assert!(!guard.record_failure("alice").await);
        assert!(!guard.record_failure("bob").await);
        assert!(guard.record_failure("alice").await);
        // alice 被锁定不影响 bob
        assert_eq!(guard.retry_after("bob").await, None);
        assert!(guard.record_failure("bob").await);
    }
}
