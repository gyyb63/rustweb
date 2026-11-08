//! 客户模块

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post, put}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合客户路由
/// - 公开: 列表、详情、选项
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let blacklist = state.token_blacklist.clone();

    // 公开路由
    let public = Router::new()
        .route("/customer", get(handler::list_customer))
        .route("/customer/options", get(handler::customer_options))
        .route("/customer/{id}", get(handler::get_customer));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/customer", post(handler::create_customer))
        .route("/customer/{id}", put(handler::update_customer))
        .route("/customer/{id}", delete(handler::delete_customer))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(blacklist, auth_middleware));

    public.merge(protected).with_state(state)
}
