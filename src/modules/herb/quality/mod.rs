//! 质量检验模块

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post, put}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合质量检验路由
/// - 公开: 列表、详情、选项
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let blacklist = state.token_blacklist.clone();

    // 公开路由
    let public = Router::new()
        .route("/quality", get(handler::list_quality_inspection))
        .route("/quality/options", get(handler::quality_inspection_options))
        .route("/quality/{id}", get(handler::get_quality_inspection));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/quality", post(handler::create_quality_inspection))
        .route("/quality/{id}", put(handler::update_quality_inspection))
        .route("/quality/{id}", delete(handler::delete_quality_inspection))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(blacklist, auth_middleware));

    public.merge(protected).with_state(state)
}
