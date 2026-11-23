//! 登录认证模块
//!
//! 提供用户登录、令牌刷新、登出与当前用户查询功能。
//! 路由前缀: `/auth`（由 app.rs 统一挂载）

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod session;
pub mod service;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::middleware::auth::auth_middleware;
use crate::middleware::permission::{permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合所有认证相关路由
///
/// 路由分为三组:
/// - public: 登录、刷新（无需认证）
/// - protected: 登出、当前用户（认证中间件保护）
/// - admin_only: 权限演示（认证中间件 + 权限中间件叠加）
pub fn routes(state: AppState) -> Router<AppState> {
    let auth_state = state.clone();

    // 公开路由: 无需认证（登录、刷新）
    let public = Router::new()
        .route("/login", post(handler::login))
        .route("/refresh", post(handler::refresh));

    // 受保护路由: 需携带有效 access token，且账号仍存在并处于启用状态
    let protected = Router::new()
        .route("/logout", post(handler::logout))
        .route("/me", get(handler::me))
        .route_layer(middleware::from_fn_with_state(
            auth_state.clone(),
            auth_middleware,
        ));

    // 权限演示路由: 认证（外层）→ 鉴权（内层）→ handler
    // 注意: axum 中间件为洋葱模型，后添加的 layer 先执行；
    //       先挂 permission 再挂 auth，实际执行顺序为 auth → permission → handler，
    //       保证权限中间件提取 Extension<AuthUser> 时已由认证中间件注入。
    let admin_only = Router::new()
        .route("/admin-only", get(handler::admin_only))
        .route_layer(middleware::from_fn_with_state(
            PermissionPolicy("admin"),
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).merge(admin_only).with_state(state)
}