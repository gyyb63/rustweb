//! 登录认证模块
//!
//! 提供用户登录、令牌刷新、登出与当前用户查询功能。
//! 路由前缀: `/auth`（由 lib.rs 以 nest 方式挂载）

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::interceptors::auth::auth_middleware;
use crate::interceptors::permission::{permission_middleware, PermissionPolicy};
use crate::utils::AppState;

/// 聚合所有认证相关路由
///
/// 路由分为三组:
/// - public: 登录、刷新（无需认证）
/// - protected: 登出、当前用户（认证拦截器保护）
/// - admin_only: 权限演示（认证拦截器 + 权限拦截器叠加）
pub fn routes(state: AppState) -> Router<AppState> {
    let blacklist = state.token_blacklist.clone();

    // 公开路由: 无需认证
    let public = Router::new()
        .route("/login", post(handler::login))
        .route("/refresh", post(handler::refresh));

    // 受保护路由: 需携带有效 access token
    let protected = Router::new()
        .route("/logout", post(handler::logout))
        .route("/me", get(handler::me))
        .route_layer(middleware::from_fn_with_state(blacklist.clone(), auth_middleware));

    // 权限演示路由: 认证（外层）→ 鉴权（内层）→ handler
    // 注意: axum 中间件为洋葱模型，后添加的 layer 先执行；
    //       先挂 permission 再挂 auth，实际执行顺序为 auth → permission → handler，
    //       保证权限拦截器提取 Extension<AuthUser> 时已由认证拦截器注入。
    let admin_only = Router::new()
        .route("/admin-only", get(handler::admin_only))
        .route_layer(middleware::from_fn_with_state(
            PermissionPolicy("admin"),
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(blacklist, auth_middleware));

    public.merge(protected).merge(admin_only).with_state(state)
}