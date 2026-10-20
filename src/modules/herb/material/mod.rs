//! 品种模块

pub mod entity;
pub mod repository;
pub mod model;
pub mod service;
pub mod handler;

use axum::{middleware, routing::{get, post, put, delete}, Router};
use crate::interceptors::permission::{permission_middleware, PermissionPolicy};
use crate::utils::AppState;

/// 聚合品种路由
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");

    // 公开路由
    let public = Router::new()
        .route("/material", get(handler::list_material))
        .route("/material/options", get(handler::material_options))
        .route("/material/{id}", get(handler::get_material));

    // 需权限的写操作路由
    let protected = Router::new()
        .route("/material", post(handler::create_material))
        .route("/material/{id}", put(handler::update_material))
        .route("/material/{id}", delete(handler::delete_material))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware));

    public.merge(protected).with_state(state)
}