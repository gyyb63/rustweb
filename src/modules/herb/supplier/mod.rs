//! 供应商模块

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post, put}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合供应商路由
/// - 公开: 列表、详情、选项
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    // 查询路由：登录后可读
    let public = Router::new()
        .route("/supplier", get(handler::list_supplier))
        .route("/supplier/options", get(handler::supplier_options))
        .route("/supplier/{id}", get(handler::get_supplier))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/supplier", post(handler::create_supplier))
        .route("/supplier/{id}", put(handler::update_supplier))
        .route("/supplier/{id}", delete(handler::delete_supplier))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
