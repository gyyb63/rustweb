//! 销售 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::sale::{model::*, service::SaleService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/sale - 创建销售订单（含明细）
pub async fn create_sale_order(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateSaleOrderRequest>,
) -> Result<Rapi<SaleOrderResponse>, ApiError> {
    Ok(Rapi::chenggon(SaleService::create(&state.db, data).await?))
}

/// PUT /api/herb/sale/:id - 更新销售订单
pub async fn update_sale_order(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateSaleOrderRequest>,
) -> Result<Rapi<SaleOrderResponse>, ApiError> {
    Ok(Rapi::chenggon(SaleService::update_order(&state.db, id, data).await?))
}

/// DELETE /api/herb/sale/:id - 删除销售订单（级联删除明细）
pub async fn delete_sale_order(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    SaleService::delete_order(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/sale/:id - 获取销售订单详情（含明细）
pub async fn get_sale_order(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<SaleOrderResponse>, ApiError> {
    Ok(Rapi::chenggon(SaleService::get_order_by_id(&state.db, id).await?))
}

/// GET /api/herb/sale - 分页列表
pub async fn list_sale_orders(
    State(state): State<AppState>,
    Query(params): Query<SaleOrderQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<SaleOrderResponse>>, ApiError> {
    Ok(Rapi::chenggon(SaleService::list_orders(&state.db, params).await?))
}

/// GET /api/herb/sale/options - 全部销售订单选项
pub async fn sale_order_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<SaleOrderOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(SaleService::all_order_options(&state.db).await?))
}
