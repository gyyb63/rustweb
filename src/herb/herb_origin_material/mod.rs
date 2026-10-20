//! 产地-品种关联模块

pub mod entity;
pub mod repository;
pub mod model;
pub mod service;
pub mod handler;

use axum::{middleware, routing::{get, post, delete}, Router};
use crate::interceptors::permission::{permission_middleware, PermissionPolicy};
use crate::utils::AppState;

/// 聚合关联路由
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");

    // 公开查询路由
    let public = Router::new()
        .route("/origin-material", get(handler::list_origin_material))
        .route("/origin-material/origin/{id}", get(handler::get_materials_by_origin))
        .route("/origin-material/material/{id}", get(handler::get_origins_by_material));

    // 需权限的写操作路由
    let protected = Router::new()
        .route("/origin-material", post(handler::create_origin_material))
        .route("/origin-material/batch", post(handler::batch_link_origin_material))
        .route("/origin-material/batch-unlink", post(handler::batch_unlink_origin_material))
        .route("/origin-material", delete(handler::delete_origin_material))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware));

    public.merge(protected).with_state(state)
}