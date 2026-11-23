//! 批次溯源模块
//!
//! 以库存批次为入口，关联 `herb_batch` 扩展表以及质检 / 采购 / 销售记录，
//! 不修改任何现有业务表结构。

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{
    middleware,
    routing::{get, put},
    Router,
};

use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合批次溯源路由
/// - 查询: 登录后可读
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    let public = Router::new()
        .route("/traceability", get(handler::list_traceability))
        .route("/traceability/{id}", get(handler::get_traceability))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // 洋葱模型：auth 在外、permission 在内
    let protected = Router::new()
        .route("/traceability/{id}", put(handler::update_traceability))
        .route_layer(middleware::from_fn_with_state(
            manage_policy,
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
