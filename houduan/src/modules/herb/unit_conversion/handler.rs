//! 单位换算规则 HTTP 处理器

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};

use crate::middleware::AuthUser;
use crate::modules::herb::unit_conversion::{model::*, service::UnitConversionService};
use crate::shared::{ApiError, AppState, IdPath, PageResponse, Rapi};

/// GET /api/herb/unit-conversion - 分页查询换算规则
pub async fn list_unit_conversions(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(params): Query<UnitConversionQueryParams>,
) -> Result<Rapi<PageResponse<UnitConversionResponse>>, ApiError> {
    Ok(Rapi::chenggon(
        UnitConversionService::list(&state.db, params).await?,
    ))
}

/// GET /api/herb/unit-conversion/{id} - 换算规则详情
pub async fn get_unit_conversion(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<UnitConversionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        UnitConversionService::get_by_id(&state.db, id).await?,
    ))
}

/// POST /api/herb/unit-conversion - 新建换算规则
pub async fn create_unit_conversion(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateUnitConversionRequest>,
) -> Result<Rapi<UnitConversionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        UnitConversionService::create(&state.db, data).await?,
    ))
}

/// PUT /api/herb/unit-conversion/{id} - 更新换算规则
pub async fn update_unit_conversion(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateUnitConversionRequest>,
) -> Result<Rapi<UnitConversionResponse>, ApiError> {
    Ok(Rapi::chenggon(
        UnitConversionService::update(&state.db, id, data).await?,
    ))
}

/// DELETE /api/herb/unit-conversion/{id} - 删除换算规则
pub async fn delete_unit_conversion(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    UnitConversionService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}
