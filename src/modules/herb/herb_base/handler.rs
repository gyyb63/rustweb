//! 药材基本信息扩展 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::herb_base::{model::*, service::HerbBaseService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/herb_base - 创建药材基本信息扩展
pub async fn create_herb_base(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateHerbBaseRequest>,
) -> Result<Rapi<HerbBaseResponse>, ApiError> {
    Ok(Rapi::chenggon(HerbBaseService::create(&state.db, data).await?))
}

/// PUT /api/herb/herb_base/:id - 更新药材基本信息扩展
pub async fn update_herb_base(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateHerbBaseRequest>,
) -> Result<Rapi<HerbBaseResponse>, ApiError> {
    Ok(Rapi::chenggon(HerbBaseService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/herb_base/:id - 删除药材基本信息扩展
pub async fn delete_herb_base(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    HerbBaseService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/herb_base/:id - 获取药材基本信息详情
pub async fn get_herb_base(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<HerbBaseResponse>, ApiError> {
    Ok(Rapi::chenggon(HerbBaseService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/herb_base - 分页列表
pub async fn list_herb_base(
    State(state): State<AppState>,
    Query(params): Query<HerbBaseQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<HerbBaseResponse>>, ApiError> {
    Ok(Rapi::chenggon(HerbBaseService::list(&state.db, params).await?))
}

/// GET /api/herb/herb_base/options - 全部药材基本信息选项 (下拉用)
pub async fn herb_base_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<HerbBaseOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(HerbBaseService::all_options(&state.db).await?))
}
