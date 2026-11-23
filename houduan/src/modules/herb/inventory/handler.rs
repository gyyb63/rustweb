//! 库存 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::inventory::{model::*, service::InventoryService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/inventory - 创建库存记录
pub async fn create_inventory(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateInventoryRequest>,
) -> Result<Rapi<InventoryResponse>, ApiError> {
    Ok(Rapi::chenggon(InventoryService::create(&state.db, data).await?))
}

/// PUT /api/herb/inventory/:id - 更新库存记录
pub async fn update_inventory(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateInventoryRequest>,
) -> Result<Rapi<InventoryResponse>, ApiError> {
    Ok(Rapi::chenggon(InventoryService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/inventory/:id - 删除库存记录
pub async fn delete_inventory(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    InventoryService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/inventory/:id - 获取库存记录详情
pub async fn get_inventory(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<InventoryResponse>, ApiError> {
    Ok(Rapi::chenggon(InventoryService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/inventory - 分页列表
pub async fn list_inventory(
    State(state): State<AppState>,
    Query(params): Query<InventoryQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<InventoryResponse>>, ApiError> {
    Ok(Rapi::chenggon(InventoryService::list(&state.db, params).await?))
}

/// GET /api/herb/inventory/options - 全部库存选项 (下拉用)
pub async fn inventory_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<InventoryOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(InventoryService::all_options(&state.db).await?))
}
