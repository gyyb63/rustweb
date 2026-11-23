//! 药方模板模块
//!
//! 药方可复用模板的增删改查，以及供熬药页使用的下拉选项。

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

/// 聚合药方路由
/// - 查询: 登录后可读
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    let public = Router::new()
        .route("/formula", get(handler::list_formulas))
        .route("/formula/options", get(handler::list_formula_options))
        .route("/formula/{id}", get(handler::get_formula))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let protected = Router::new()
        .route("/formula", post(handler::create_formula))
        .route("/formula/{id}", put(handler::update_formula))
        .route("/formula/{id}", delete(handler::delete_formula))
        .route_layer(middleware::from_fn_with_state(
            manage_policy,
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
