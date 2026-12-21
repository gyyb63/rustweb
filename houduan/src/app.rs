//! 应用路由装配
//!
//! 只负责把各业务模块的路由与全局中间件组装成最终的 `Router`，
//! 不包含任何业务逻辑。启动流程（配置、日志、数据库）保留在 `lib.rs::run()`。

use axum::{middleware, Router};

use crate::chat;
use crate::middleware::print_logger;
use crate::modules;
use crate::shared::AppState;

/// 构建应用路由
///
/// - `/auth/*`       → `modules::auth`
/// - `/api/herb/*`   → `modules::herb`
/// - `/api/admin/*`  → `modules::user`（用户管理，admin-only）
/// - `/chat/*`       → `chat`（WebSocket 聊天室 + 历史消息）
/// - 全局请求日志中间件 `print_logger`
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .nest("/auth", modules::auth::routes(state.clone()))
        .nest("/api/herb", modules::herb::routes(state.clone()))
        .nest("/api/admin", modules::user::routes(state.clone()))
        .nest("/chat", chat::routes(state.clone()))
        .layer(middleware::from_fn(print_logger))
        .with_state(state)
}
