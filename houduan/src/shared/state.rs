//! 全局应用状态与令牌黑名单

use std::collections::HashSet;
use std::sync::Arc;

use tokio::sync::RwLock;

use super::LoginGuard;

/// 内存令牌黑名单
///
/// 用于会话管理中的"登出"能力：登出的令牌被加入黑名单，认证中间件命中即拒绝。
/// 基于 tokio::sync::RwLock，可在多个任务间安全共享；
/// 数据存于内存，服务重启后自动清空（后续可平滑迁移到 Redis）。
#[derive(Clone, Default)]
pub struct TokenBlacklist {
    inner: Arc<RwLock<HashSet<String>>>,
}

impl TokenBlacklist {
    /// 将令牌加入黑名单
    /// - token: 待注销的令牌原串
    pub async fn add(&self, token: String) {
        self.inner.write().await.insert(token);
    }

    /// 判断令牌是否已在黑名单中
    /// - token: 待查询的令牌原串
    /// - 返回: true 表示已注销，false 表示未命中
    pub async fn contains(&self, token: &str) -> bool {
        self.inner.read().await.contains(token)
    }

    /// 从黑名单移除令牌（供过期清理任务使用）
    /// - token: 待移除的令牌原串
    pub async fn remove(&self, token: &str) {
        self.inner.write().await.remove(token);
    }
}

/// 全局应用状态
///
/// 通过 axum 状态注入在 handler 与中间件间共享；字段需满足 Clone。
#[derive(Clone)]
pub struct AppState {
    /// 数据库连接
    pub db: sea_orm::DatabaseConnection,
    /// 登出令牌黑名单（登出处理与认证中间件共用同一份实例）
    pub token_blacklist: TokenBlacklist,
    /// 登录失败频控（按用户名锁定，进程内实现）
    pub login_guard: LoginGuard,
}
