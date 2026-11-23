//! 处方调剂 HTTP 处理器

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};

use crate::middleware::AuthUser;
use crate::modules::herb::prescription::{model::*, service::PrescriptionService};
use crate::shared::{ApiError, AppState, IdPath, PageResponse, Rapi};

/// GET /api/herb/prescription - 处方分页列表
pub async fn list_prescriptions(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(params): Query<PrescriptionQueryParams>,
) -> Result<Rapi<PageResponse<PrescriptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(
        PrescriptionService::list(&state.db, params).await?,
    ))
}

/// GET /api/herb/prescription/{id} - 处方详情（含明细）
pub async fn get_prescription(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<PrescriptionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        PrescriptionService::get_by_id(&state.db, id).await?,
    ))
}

/// POST /api/herb/prescription - 新建处方
pub async fn create_prescription(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreatePrescriptionRequest>,
) -> Result<Rapi<PrescriptionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        PrescriptionService::create(&state.db, data).await?,
    ))
}

/// PUT /api/herb/prescription/{id} - 更新处方
pub async fn update_prescription(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdatePrescriptionRequest>,
) -> Result<Rapi<PrescriptionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        PrescriptionService::update(&state.db, id, data).await?,
    ))
}

/// DELETE /api/herb/prescription/{id} - 删除处方
pub async fn delete_prescription(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    PrescriptionService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// POST /api/herb/prescription/{id}/status - 更新调剂状态
pub async fn update_prescription_status(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdatePrescriptionStatusRequest>,
) -> Result<Rapi<PrescriptionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        PrescriptionService::update_status(&state.db, id, data).await?,
    ))
}
