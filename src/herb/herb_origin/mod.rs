//! 产地模块

pub mod entity;
pub mod repository;
pub mod model;
pub mod service;
pub mod handler;

use axum::{middleware, routing::{get, post, put, delete}, Router};
use crate::interceptors::permission::{permission_middleware, PermissionPolicy};
use crate::utils::AppState;

/// 聚合产地路由
/// - 公开: 列表、详情、选项
/// - 写操作: 需 herb:manage 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");

    // 公开路由
    let public = Router::new()
        .route("/origin", get(handler::list_origin))
        .route("/origin/options", get(handler::origin_options))
        .route("/origin/{id}", get(handler::get_origin));

    // 需权限的写操作路由
    let protected = Router::new()
        .route("/origin", post(handler::create_origin))
        .route("/origin/{id}", put(handler::update_origin))
        .route("/origin/{id}", delete(handler::delete_origin))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware));
        // 认证拦截器会在 lib.rs 全局层或上层路由挂载，这里只挂权限
        // 如需独立认证，可额外 .route_layer(auth_middleware)

    public.merge(protected).with_state(state)
}