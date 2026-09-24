//! 登录认证模块
//!
//! 提供用户登录、注册、Token 刷新、登出等认证相关功能。
//! 路由前缀: `/auth`

pub mod model;
pub mod service;
pub mod handler;
pub mod repository;
pub mod entity;
mod auth_middleware;

use axum::{
    middleware,
    routing::{get, post},
    Router,
};
// use crate::login::handler::{login, register, logout, refresh_token, current_user, AppState};
// use crate::login::auth_middleware::{auth_middleware, TokenBlacklist};

/// 聚合所有认证相关路由
pub fn routes() -> Router {

//
    // 公开路由 (无需认证)
    let public_routes = Router::new()
        .route("/login", post(handler::login));
    return public_routes;

//
//     // 受保护路由 (需认证)
//     let protected_routes = Router::new()
//         .route("/logout", post(logout))
//         .route("/me", get(current_user))
//         .layer(middleware::from_fn_with_state(
//             blacklist.clone(),
//             auth_middleware,
//         ));
//
//     Router::new()
//         .merge(public_routes)
//         .merge(protected_routes)
//         .layer(axum::Extension(blacklist))
//         .with_state(state)
}