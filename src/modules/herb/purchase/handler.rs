//! 采购 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::purchase::{model::*, service::PurchaseService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/purchase - 创建采购订单（含明细）
pub async fn create_purchase_order(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreatePurchaseOrderRequest>,
) -> Result<Rapi<PurchaseOrderResponse>, ApiError> {
    Ok(Rapi::chenggon(PurchaseService::create(&state.db, data).await?))
}

/// PUT /api/herb/purchase/:id - 更新采购订单
pub async fn update_purchase_order(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdatePurchaseOrderRequest>,
) -> Result<Rapi<PurchaseOrderResponse>, ApiError> {
    Ok(Rapi::chenggon(PurchaseService::update_order(&state.db, id, data).await?))
}

/// DELETE /api/herb/purchase/:id - 删除采购订单（级联删除明细）
pub async fn delete_purchase_order(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    PurchaseService::delete_order(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/purchase/:id - 获取采购订单详情（含明细）
pub async fn get_purchase_order(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<PurchaseOrderResponse>, ApiError> {
    Ok(Rapi::chenggon(PurchaseService::get_order_by_id(&state.db, id).await?))
}

/// GET /api/herb/purchase - 分页列表
pub async fn list_purchase_orders(
    State(state): State<AppState>,
    Query(params): Query<PurchaseOrderQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<PurchaseOrderResponse>>, ApiError> {
    Ok(Rapi::chenggon(PurchaseService::list_orders(&state.db, params).await?))
}

/// GET /api/herb/purchase/options - 全部采购订单选项
pub async fn purchase_order_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<PurchaseOrderOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(PurchaseService::all_order_options(&state.db).await?))
}
