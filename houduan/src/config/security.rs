//! 安全相关配置
//!
//! 对应 `config.yml.bak` 的 `security` 节：
//! ```yaml
//! security:
//!   login_max_failures: 5
//!   login_lockout_seconds: 300
//!   permission_cache_ttl_sec: 60
//!   permission_cache_max_size: 10000
//!   bcrypt_cost: 12
//! ```
//!
//! 当前登录频控使用前两项；其余字段为后续权限缓存/密码哈希预留。

use serde::{Deserialize, Serialize};

/// 安全配置
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SecurityConfig {
    /// 触发账号锁定前允许的连续登录失败次数
    login_max_failures: u32,
    /// 账号锁定时长（秒）
    login_lockout_seconds: u64,
    /// 权限缓存有效期（秒，预留）
    permission_cache_ttl_sec: u64,
    /// 权限缓存最大条目数（预留）
    permission_cache_max_size: usize,
    /// bcrypt 哈希成本（预留，用于后续用户管理写接口）
    bcrypt_cost: u32,
}

impl SecurityConfig {
    /// 获取登录失败次数阈值
    pub fn get_login_max_failures(&self) -> u32 {
        self.login_max_failures
    }

    /// 获取账号锁定时长（秒）
    pub fn get_login_lockout_seconds(&self) -> u64 {
        self.login_lockout_seconds
    }

    /// 获取权限缓存有效期（秒）
    pub fn get_permission_cache_ttl_sec(&self) -> u64 {
        self.permission_cache_ttl_sec
    }

    /// 获取权限缓存最大条目数
    pub fn get_permission_cache_max_size(&self) -> usize {
        self.permission_cache_max_size
    }

    /// 获取 bcrypt 哈希成本
    pub fn get_bcrypt_cost(&self) -> u32 {
        self.bcrypt_cost
    }
}
