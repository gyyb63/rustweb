//! 批次溯源 HTTP 处理器

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};

use crate::middleware::AuthUser;
use crate::modules::herb::traceability::{model::*, service::TraceabilityService};
use crate::shared::{ApiError, AppState, IdPath, PageResponse, Rapi};

/// GET /api/herb/traceability - 批次溯源分页列表
pub async fn list_traceability(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(params): Query<TraceabilityQueryParams>,
) -> Result<Rapi<PageResponse<TraceabilityResponse>>, ApiError> {
    Ok(Rapi::chenggon(TraceabilityService::list(&state.db, params).await?))
}

/// GET /api/herb/traceability/{id} - 批次溯源详情
pub async fn get_traceability(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<TraceabilityDetailResponse>, ApiError> {
    Ok(Rapi::chenggon(TraceabilityService::detail(&state.db, id).await?))
}

/// PUT /api/herb/traceability/{id} - 更新批次溯源信息
pub async fn update_traceability(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateTraceabilityRequest>,
) -> Result<Rapi<TraceabilityResponse>, ApiError> {
    Ok(Rapi::chenggon(
        TraceabilityService::update(&state.db, id, data).await?,
    ))
}
