//! 通用工具模块
//!
//! 提供统一响应包装（Rapi）、全局应用状态（AppState）、
//! 内存令牌黑名单（TokenBlacklist）以及 JWT 工具子模块。

use std::collections::HashSet;
use std::sync::Arc;

use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

pub mod jwt;

/// 统一响应包装结构体
///
/// 所有接口均以 `{code, msg, data}` 形状返回 JSON：
/// - code: 业务状态码（200 成功；400/401/403/404/500 错误），与 HTTP 状态码一致
/// - msg: 提示信息
/// - data: 业务数据（错误时为 null）
#[derive(Deserialize, Serialize)]
pub struct Rapi<T> {
    code: Option<i32>,
    msg: Option<String>,
    data: Option<T>,
}

impl<T: Serialize> IntoResponse for Rapi<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

impl<T> Rapi<T> {
    /// 构造错误响应（默认状态码 500）
    /// - msg: 错误提示信息
    pub fn err(msg: &str) -> Rapi<T> {
        Self {
            msg: Some(msg.to_string()),
            code: Some(500),
            data: None,
        }
    }

    /// 构造指定状态码的错误响应
    /// - code: 业务/HTTP 状态码（如 400/401/403/404/500）
    /// - msg: 错误提示信息
    pub fn err_with_code(code: i32, msg: &str) -> Rapi<T> {
        Self {
            msg: Some(msg.to_string()),
            code: Some(code),
            data: None,
        }
    }

    /// 构造成功响应（状态码 200）
    /// - data: 业务数据
    pub fn chenggon(data: T) -> Rapi<T> {
        Self {
            msg: Some("成功".to_string()),
            data: Some(data),
            code: Some(200),
        }
    }
}

/// 内存令牌黑名单
///
/// 用于会话管理中的"登出"能力：登出的令牌被加入黑名单，认证拦截器命中即拒绝。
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
/// 通过 axum 状态注入在各 handler 与拦截器间共享；字段需满足 Clone。
#[derive(Clone)]
pub struct AppState {
    /// 数据库连接
    pub db: sea_orm::DatabaseConnection,
    /// 登出令牌黑名单（登出处理与认证拦截器共用同一份实例）
    pub token_blacklist: TokenBlacklist,
}