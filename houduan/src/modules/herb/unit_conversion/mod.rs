//! 单位换算模块
//!
//! 维护“药方剂量单位 -> 库存单位”的换算规则。
//! 支持药材专用规则（优先）与全局规则（兜底），允许经中转单位多跳换算。

pub mod converter;
pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    middleware,
    routing::{delete, get, post, put},
    Router,
};

use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合单位换算路由
/// - 查询: 登录后可读
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    let public = Router::new()
        .route("/unit-conversion", get(handler::list_unit_conversions))
        .route("/unit-conversion/{id}", get(handler::get_unit_conversion))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let protected = Router::new()
        .route("/unit-conversion", post(handler::create_unit_conversion))
        .route(
            "/unit-conversion/{id}",
            put(handler::update_unit_conversion),
        )
        .route(
            "/unit-conversion/{id}",
            delete(handler::delete_unit_conversion),
        )
        .route_layer(middleware::from_fn_with_state(
            manage_policy,
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
