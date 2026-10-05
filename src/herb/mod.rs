//! 药材业务模块入口

pub mod common;
pub mod herb_origin;
pub mod herb_category;
pub mod herb_material;
pub mod herb_origin_material;

use axum::Router;
use crate::utils::AppState;

/// 聚合所有药材相关路由，前缀 /api/herb
pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .nest("/origin", herb_origin::routes(state.clone()))
        .nest("/category", herb_category::routes(state.clone()))
        .nest("/material", herb_material::routes(state.clone()))
        .nest("/origin-material", herb_origin_material::routes(state.clone()))
        .with_state(state)
}