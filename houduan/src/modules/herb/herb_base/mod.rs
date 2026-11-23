//! 药材基本信息扩展模块（中医特色字段）

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post, put}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合药材基本信息扩展路由
/// - 查询: 登录后可读（列表、详情、选项）
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    // 查询路由：登录后可读
    let public = Router::new()
        .route("/herb_base", get(handler::list_herb_base))
        .route("/herb_base/options", get(handler::herb_base_options))
        .route("/herb_base/{id}", get(handler::get_herb_base))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/herb_base", post(handler::create_herb_base))
        .route("/herb_base/{id}", put(handler::update_herb_base))
        .route("/herb_base/{id}", delete(handler::delete_herb_base))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
