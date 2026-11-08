//! 质量检验 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::quality::{model::*, service::QualityService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/quality - 创建质量检验记录
pub async fn create_quality_inspection(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateQualityInspectionRequest>,
) -> Result<Rapi<QualityInspectionResponse>, ApiError> {
    Ok(Rapi::chenggon(QualityService::create(&state.db, data).await?))
}

/// PUT /api/herb/quality/:id - 更新质量检验记录
pub async fn update_quality_inspection(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateQualityInspectionRequest>,
) -> Result<Rapi<QualityInspectionResponse>, ApiError> {
    Ok(Rapi::chenggon(QualityService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/quality/:id - 删除质量检验记录
pub async fn delete_quality_inspection(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    QualityService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/quality/:id - 获取质量检验记录详情
pub async fn get_quality_inspection(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<QualityInspectionResponse>, ApiError> {
    Ok(Rapi::chenggon(QualityService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/quality - 分页列表
pub async fn list_quality_inspection(
    State(state): State<AppState>,
    Query(params): Query<QualityInspectionQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<QualityInspectionResponse>>, ApiError> {
    Ok(Rapi::chenggon(QualityService::list(&state.db, params).await?))
}

/// GET /api/herb/quality/options - 全部质量检验选项 (下拉用)
pub async fn quality_inspection_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<QualityInspectionOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(QualityService::all_options(&state.db).await?))
}
