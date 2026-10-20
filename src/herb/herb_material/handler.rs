//! 品种 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::interceptors::{ApiError, AuthUser};
use crate::herb::herb_material::{model::*, service::MaterialService};
use crate::utils::{AppState, Rapi};
use crate::herb::common::IdPath;

/// POST /api/herb/material - 创建品种
pub async fn create_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateMaterialRequest>,
) -> Result<Rapi<MaterialResponse>, ApiError> {
    Ok(Rapi::chenggon(MaterialService::create(&state.db, data).await?))
}

/// PUT /api/herb/material/:id - 更新品种
pub async fn update_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateMaterialRequest>,
) -> Result<Rapi<MaterialResponse>, ApiError> {
    Ok(Rapi::chenggon(MaterialService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/material/:id - 删除品种
pub async fn delete_material(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    MaterialService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/material/:id - 获取品种详情
pub async fn get_material(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<MaterialResponse>, ApiError> {
    Ok(Rapi::chenggon(MaterialService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/material - 分页列表
pub async fn list_material(
    State(state): State<AppState>,
    Query(params): Query<MaterialQueryParams>,
) -> Result<Rapi<crate::herb::common::PageResponse<MaterialResponse>>, ApiError> {
    Ok(Rapi::chenggon(MaterialService::list(&state.db, params).await?))
}

/// GET /api/herb/material/options - 全部品种选项
pub async fn material_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<MaterialOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(MaterialService::all_options(&state.db).await?))
}