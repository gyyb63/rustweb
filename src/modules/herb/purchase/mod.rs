//! 采购模块（订单 + 明细）

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post, put}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合采购路由
/// - 公开: 列表、详情、选项
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let blacklist = state.token_blacklist.clone();

    // 公开路由
    let public = Router::new()
        .route("/purchase", get(handler::list_purchase_orders))
        .route("/purchase/options", get(handler::purchase_order_options))
        .route("/purchase/{id}", get(handler::get_purchase_order));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/purchase", post(handler::create_purchase_order))
        .route("/purchase/{id}", put(handler::update_purchase_order))
        .route("/purchase/{id}", delete(handler::delete_purchase_order))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(blacklist, auth_middleware));

    public.merge(protected).with_state(state)
}
