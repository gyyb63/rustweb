//! 处方调剂模块
//!
//! 处方主表 + 明细表的事务写入，以及 `待调剂 -> 调剂中 -> 已完成` /
//! `待调剂|调剂中 -> 已取消` 的状态流转。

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

/// 聚合处方调剂路由
/// - 查询: 登录后可读
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    let public = Router::new()
        .route("/prescription", get(handler::list_prescriptions))
        .route("/prescription/{id}", get(handler::get_prescription))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // 洋葱模型：auth 在外、permission 在内
    let protected = Router::new()
        .route("/prescription", post(handler::create_prescription))
        .route("/prescription/{id}", put(handler::update_prescription))
        .route("/prescription/{id}", delete(handler::delete_prescription))
        .route(
            "/prescription/{id}/status",
            post(handler::update_prescription_status),
        )
        .route_layer(middleware::from_fn_with_state(
            manage_policy,
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
