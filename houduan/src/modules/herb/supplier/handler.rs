//! 供应商 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::supplier::{model::*, service::SupplierService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/supplier - 创建供应商
pub async fn create_supplier(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateSupplierRequest>,
) -> Result<Rapi<SupplierResponse>, ApiError> {
    Ok(Rapi::chenggon(SupplierService::create(&state.db, data).await?))
}

/// PUT /api/herb/supplier/:id - 更新供应商
pub async fn update_supplier(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateSupplierRequest>,
) -> Result<Rapi<SupplierResponse>, ApiError> {
    Ok(Rapi::chenggon(SupplierService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/supplier/:id - 删除供应商
pub async fn delete_supplier(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    SupplierService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/supplier/:id - 获取供应商详情
pub async fn get_supplier(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<SupplierResponse>, ApiError> {
    Ok(Rapi::chenggon(SupplierService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/supplier - 分页列表
pub async fn list_supplier(
    State(state): State<AppState>,
    Query(params): Query<SupplierQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<SupplierResponse>>, ApiError> {
    Ok(Rapi::chenggon(SupplierService::list(&state.db, params).await?))
}

/// GET /api/herb/supplier/options - 全部供应商选项 (下拉用)
pub async fn supplier_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<SupplierOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(SupplierService::all_options(&state.db).await?))
}
