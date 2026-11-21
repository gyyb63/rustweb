//! 产地-品种关联模块

pub mod entity;
pub mod handler;
pub mod model;
pub mod repository;
pub mod service;

use axum::{middleware, routing::{delete, get, post}, Router};
use crate::middleware::{auth_middleware, permission_middleware, PermissionPolicy};
use crate::shared::AppState;

/// 聚合关联路由
/// - 查询: 登录后可读
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    // 查询路由：登录后可读
    let public = Router::new()
        .route("/origin-material", get(handler::list_origin_material))
        .route("/origin-material/origin/{id}", get(handler::get_materials_by_origin))
        .route("/origin-material/material/{id}", get(handler::get_origins_by_material))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // 写操作路由: 洋葱模型，auth 在外、permission 在内
    let protected = Router::new()
        .route("/origin-material", post(handler::create_origin_material))
        .route("/origin-material/batch", post(handler::batch_link_origin_material))
        .route("/origin-material/batch-unlink", post(handler::batch_unlink_origin_material))
        .route("/origin-material", delete(handler::delete_origin_material))
        .route_layer(middleware::from_fn_with_state(manage_policy, permission_middleware))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
