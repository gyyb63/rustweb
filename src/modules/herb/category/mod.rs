//! 分类模块

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post, put}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合分类路由
/// - 公开: 列表、详情、树、选项
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let blacklist = state.token_blacklist.clone();

    // 公开路由
    let public = Router::new()
        .route("/category", get(handler::list_category))
        .route("/category/tree", get(handler::category_tree))
        .route("/category/options", get(handler::category_options))
        .route("/category/{id}", get(handler::get_category));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/category", post(handler::create_category))
        .route("/category/{id}", put(handler::update_category))
        .route("/category/{id}", delete(handler::delete_category))
        .route("/category/{id}/sort", put(handler::update_category_sort))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(blacklist, auth_middleware));

    public.merge(protected).with_state(state)
}
