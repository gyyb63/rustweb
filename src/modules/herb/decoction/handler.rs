//! 熬药记录 HTTP 处理器

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};

use crate::middleware::AuthUser;
use crate::modules::herb::decoction::{model::*, service::DecoctionService};
use crate::shared::{ApiError, AppState, IdPath, PageResponse, Rapi};

/// GET /api/herb/decoction - 熬药记录分页列表
pub async fn list_decoctions(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(params): Query<DecoctionQueryParams>,
) -> Result<Rapi<PageResponse<DecoctionResponse>>, ApiError> {
    Ok(Rapi::chenggon(
        DecoctionService::list(&state.db, params).await?,
    ))
}

/// GET /api/herb/decoction/{id} - 熬药详情（含扣库明细）
pub async fn get_decoction(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<DecoctionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        DecoctionService::get_by_id(&state.db, id).await?,
    ))
}

/// POST /api/herb/decoction - 创建熬药记录
pub async fn create_decoction(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateDecoctionRequest>,
) -> Result<Rapi<DecoctionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        DecoctionService::create(&state.db, data).await?,
    ))
}

/// PUT /api/herb/decoction/{id} - 更新待确认的熬药记录
pub async fn update_decoction(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateDecoctionRequest>,
) -> Result<Rapi<DecoctionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        DecoctionService::update(&state.db, id, data).await?,
    ))
}

/// DELETE /api/herb/decoction/{id} - 删除熬药记录
pub async fn delete_decoction(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    DecoctionService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// POST /api/herb/decoction/{id}/confirm - 确认熬药并扣减库存
pub async fn confirm_decoction(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<DecoctionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        DecoctionService::confirm(&state.db, id).await?,
    ))
}

/// POST /api/herb/decoction/{id}/cancel - 取消待确认的熬药记录
pub async fn cancel_decoction(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<DecoctionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        DecoctionService::cancel(&state.db, id).await?,
    ))
}
