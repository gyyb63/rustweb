//! 产地-品种关联 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::interceptors::{ApiError, AuthUser};
use crate::herb::herb_origin_material::{model::*, service::OriginMaterialService};
use crate::utils::{AppState, Rapi};
use crate::herb::common::IdPath;

/// POST /api/herb/origin-material - 创建单条关联
pub async fn create_origin_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateOriginMaterialRequest>,
) -> Result<Rapi<OriginMaterialResponse>, ApiError> {
    Ok(Rapi::chenggon(OriginMaterialService::create(&state.db, data).await?))
}

/// POST /api/herb/origin-material/batch - 批量关联 (一个品种关联多个产地)
pub async fn batch_link_origin_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<BatchLinkRequest>,
) -> Result<Rapi<Vec<OriginMaterialResponse>>, ApiError> {
    Ok(Rapi::chenggon(OriginMaterialService::batch_link(&state.db, data).await?))
}

/// POST /api/herb/origin-material/batch-unlink - 批量解除
pub async fn batch_unlink_origin_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<BatchUnlinkRequest>,
) -> Result<Rapi<()>, ApiError> {
    OriginMaterialService::batch_unlink(&state.db, data).await?;
    Ok(Rapi::chenggon(()))
}

/// DELETE /api/herb/origin-material - 删除单条关联 (body 传 origin_id + material_id)
pub async fn delete_origin_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateOriginMaterialRequest>,
) -> Result<Rapi<()>, ApiError> {
    OriginMaterialService::delete(&state.db, data.origin_id, data.material_id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/origin-material - 分页列表 (支持 origin_id/material_id 双向筛选)
pub async fn list_origin_material(
    State(state): State<AppState>,
    Query(params): Query<OriginMaterialQueryParams>,
) -> Result<Rapi<crate::herb::common::PageResponse<OriginMaterialResponse>>, ApiError> {
    let resp = if let Some(oid) = params.origin_id {
        OriginMaterialService::list_by_origin(&state.db, oid, params.page.page, params.page.page_size).await?
    } else if let Some(mid) = params.material_id {
        OriginMaterialService::list_by_material(&state.db, mid, params.page.page, params.page.page_size).await?
    } else {
        return Err(ApiError::BadRequest("必须指定 origin_id 或 material_id".to_string()));
    };
    Ok(Rapi::chenggon(resp))
}

/// GET /api/herb/origin-material/origin/:id - 产地关联的品种详情
pub async fn get_materials_by_origin(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<OriginWithMaterialsResponse>, ApiError> {
    Ok(Rapi::chenggon(OriginMaterialService::get_materials_by_origin(&state.db, id).await?))
}

/// GET /api/herb/origin-material/material/:id - 品种关联的产地详情
pub async fn get_origins_by_material(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<MaterialWithOriginsResponse>, ApiError> {
    Ok(Rapi::chenggon(OriginMaterialService::get_origins_by_material(&state.db, id).await?))
}