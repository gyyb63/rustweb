//! 全局应用状态与令牌黑名单

use std::collections::HashSet;
use std::sync::Arc;

use tokio::sync::{broadcast, RwLock};

use super::LoginGuard;

/// 聊天室广播事件（进程内）
///
/// payload 为已序列化的消息 JSON 字符串，room 用于按房间分发；
/// 这里刻意不依赖 chat 模块的 DTO，避免 shared 反向引用业务代码。
#[derive(Clone, Debug)]
pub struct ChatEvent {
    /// 目标房间
    pub room: String,
    /// 消息 JSON 文本
    pub payload: String,
}

/// 聊天室消息总线
///
/// 基于 `tokio::sync::broadcast`，每个 WebSocket 连接订阅一个接收端；
/// 服务重启后连接与总线一起销毁，历史消息由 `chat_messages` 表持久化。
#[derive(Clone, Debug)]
pub struct ChatHub {
    tx: broadcast::Sender<ChatEvent>,
}

impl ChatHub {
    /// 创建总线，缓冲最近的 256 条事件
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self { tx }
    }

    /// 订阅消息（每个 WebSocket 连接调用一次）
    pub fn subscribe(&self) -> broadcast::Receiver<ChatEvent> {
        self.tx.subscribe()
    }

    /// 向所有订阅者广播消息；无订阅者时返回 false（消息仍已落库）
    pub fn publish(&self, event: ChatEvent) -> bool {
        self.tx.send(event).is_ok()
    }
}

impl Default for ChatHub {
    fn default() -> Self {
        Self::new()
    }
}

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
    /// 聊天室进程内广播总线（持久化数据仍在 chat_messages 表）
    pub chat_hub: ChatHub,
}
