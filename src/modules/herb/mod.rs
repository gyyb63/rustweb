//! 药材业务模块入口
//!
//! 子模块只声明自己的相对路径（`/origin`、`/category` 等），
//! 由本文件 merge 后统一挂到 `/api/herb` 前缀（见 `app.rs`）。

pub mod category;
pub mod material;
pub mod origin;
pub mod origin_material;

use axum::Router;
use crate::shared::AppState;

/// 聚合所有药材相关路由，前缀 /api/herb
pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(origin::routes(state.clone()))
        .merge(category::routes(state.clone()))
        .merge(material::routes(state.clone()))
        .merge(origin_material::routes(state.clone()))
        .with_state(state)
}
