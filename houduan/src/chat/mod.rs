//! 聊天室模块
//!
//! 采用方案 B（消息持久化）：
//! - `GET /chat/ws`：WebSocket 实时收发，消息落 `chat_messages` 表并广播给同房间连接；
//! - `GET /chat/history`：登录后分页查询历史消息。
//!
//! WebSocket 握手无法走常规 `auth_middleware`（浏览器不能自定义请求头），
//! 因此在 handler 中复用 `verify_access_token` 完成同一套认证/会话校验。
//! 历史查询挂 `auth_middleware`，消息写入发生在已认证的 WS 连接上，无需额外权限策略。

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;
pub mod ws;

use axum::{middleware, routing::get, Router};

use crate::middleware::auth_middleware;
use crate::shared::AppState;

/// 聚合聊天室路由，由 `app.rs` 挂到 `/chat` 前缀
pub fn routes(state: AppState) -> Router<AppState> {
    // 历史查询：登录后可读
    let history = Router::new()
        .route("/history", get(handler::history))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // WebSocket：握手时自行校验 token（query 参数）
    let realtime = Router::new().route("/ws", get(handler::ws_handler));

    history.merge(realtime).with_state(state)
}
