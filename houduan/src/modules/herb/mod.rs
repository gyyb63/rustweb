//! 药材业务模块入口
//!
//! 子模块只声明自己的相对路径（`/origin`、`/category` 等），
//! 由本文件 merge 后统一挂到 `/api/herb` 前缀（见 `app.rs`）。

pub mod category;
pub mod customer;
pub mod decoction;
pub mod formula;
pub mod herb_base;
pub mod inventory;
pub mod lookup;
pub mod material;
pub mod origin;
pub mod origin_material;
pub mod prescription;
pub mod purchase;
pub mod quality;
pub mod sale;
pub mod supplier;
pub mod traceability;
pub mod unit_conversion;
use axum::Router;
use crate::shared::AppState;

/// 聚合所有药材相关路由，前缀 /api/herb
pub fn routes(state: AppState) -> Router<AppState> {
    Router::new()
        .merge(origin::routes(state.clone()))
        .merge(category::routes(state.clone()))
        .merge(material::routes(state.clone()))
        .merge(origin_material::routes(state.clone()))
        .merge(supplier::routes(state.clone()))
        .merge(customer::routes(state.clone()))
        .merge(purchase::routes(state.clone()))
        .merge(sale::routes(state.clone()))
        .merge(inventory::routes(state.clone()))
        .merge(quality::routes(state.clone()))
        .merge(herb_base::routes(state.clone()))
        .merge(traceability::routes(state.clone()))
        .merge(prescription::routes(state.clone()))
        .merge(formula::routes(state.clone()))
        .merge(decoction::routes(state.clone()))
        .merge(unit_conversion::routes(state.clone()))
        .with_state(state)
}
