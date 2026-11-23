//! 用户管理模块入口
//!
//! 路由前缀 `/api/admin`（由 `app.rs` 统一挂载）。
//! 全部接口均为 admin-only；认证在外层、权限在内层，保证权限中间件执行时
//! `Extension<AuthUser>` 已由认证中间件注入。

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    middleware,
    routing::{get, post, put},
    Router,
};

use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合用户管理路由
pub fn routes(state: AppState) -> Router<AppState> {
    let admin_policy = PermissionPolicy("admin");

    Router::new()
        .route(
            "/users",
            get(handler::list_users).post(handler::create_user),
        )
        .route(
            "/users/{id}",
            get(handler::get_user).put(handler::update_user),
        )
        .route("/users/{id}/reset-password", post(handler::reset_password))
        .route("/users/{id}/status", put(handler::update_status))
        .route("/stores/options", get(handler::store_options))
        .route("/roles/options", get(handler::role_options))
        // 内层：权限校验
        .route_layer(middleware::from_fn_with_state(
            admin_policy,
            permission_middleware,
        ))
        // 外层：认证（后挂先执行）
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ))
        .with_state(state)
}
