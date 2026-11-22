//! 熬药记录模块
//!
//! 创建时选药方 + 份数并复制明细快照；确认时按批次扣库，已确认记录只读。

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

/// 聚合熬药路由
/// - 查询: 登录后可读
/// - 写操作: 认证 + `herb:manage` 权限
pub fn routes(state: AppState) -> Router<AppState> {
    let manage_policy = PermissionPolicy("herb:manage");
    let auth_state = state.clone();

    let public = Router::new()
        .route("/decoction", get(handler::list_decoctions))
        .route("/decoction/{id}", get(handler::get_decoction))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let protected = Router::new()
        .route("/decoction", post(handler::create_decoction))
        .route("/decoction/{id}", put(handler::update_decoction))
        .route("/decoction/{id}", delete(handler::delete_decoction))
        .route("/decoction/{id}/confirm", post(handler::confirm_decoction))
        .route("/decoction/{id}/cancel", post(handler::cancel_decoction))
        .route_layer(middleware::from_fn_with_state(
            manage_policy,
            permission_middleware,
        ))
        .route_layer(middleware::from_fn_with_state(auth_state, auth_middleware));

    public.merge(protected).with_state(state)
}
