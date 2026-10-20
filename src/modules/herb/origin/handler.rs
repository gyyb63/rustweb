//! 产地 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::interceptors::{ApiError, AuthUser};
use crate::herb::herb_origin::{model::*, service::OriginService};
use crate::utils::{AppState, Rapi};
use crate::herb::common::IdPath;

/// POST /api/herb/origin - 创建产地
pub async fn create_origin(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateOriginRequest>,
) -> Result<Rapi<OriginResponse>, ApiError> {
    Ok(Rapi::chenggon(OriginService::create(&state.db, data).await?))
}

/// PUT /api/herb/origin/:id - 更新产地
pub async fn update_origin(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateOriginRequest>,
) -> Result<Rapi<OriginResponse>, ApiError> {
    Ok(Rapi::chenggon(OriginService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/origin/:id - 删除产地
pub async fn delete_origin(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    OriginService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/origin/:id - 获取产地详情
pub async fn get_origin(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<OriginResponse>, ApiError> {
    Ok(Rapi::chenggon(OriginService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/origin - 分页列表
pub async fn list_origin(
    State(state): State<AppState>,
    Query(params): Query<OriginQueryParams>,
) -> Result<Rapi<crate::herb::common::PageResponse<OriginResponse>>, ApiError> {
    Ok(Rapi::chenggon(OriginService::list(&state.db, params).await?))
}

/// GET /api/herb/origin/options - 全部产地选项 (下拉用)
pub async fn origin_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<OriginOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(OriginService::all_options(&state.db).await?))
}