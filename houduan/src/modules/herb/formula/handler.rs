//! 药方模板 HTTP 处理器

use axum::{
    extract::{Path, Query, State},
    Extension, Json,
};

use crate::middleware::AuthUser;
use crate::modules::herb::formula::{model::*, service::FormulaService};
use crate::shared::{ApiError, AppState, IdPath, PageResponse, Rapi};

/// GET /api/herb/formula - 药方分页列表
pub async fn list_formulas(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(params): Query<FormulaQueryParams>,
) -> Result<Rapi<PageResponse<FormulaResponse>>, ApiError> {
    Ok(Rapi::chenggon(
        FormulaService::list(&state.db, params).await?,
    ))
}

/// GET /api/herb/formula/options - 药方下拉选项
pub async fn list_formula_options(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<Rapi<Vec<FormulaOption>>, ApiError> {
    Ok(Rapi::chenggon(FormulaService::options(&state.db).await?))
}

/// GET /api/herb/formula/{id} - 药方详情（含明细）
pub async fn get_formula(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<FormulaResponse>, ApiError> {
    Ok(Rapi::chenggon(
        FormulaService::get_by_id(&state.db, id).await?,
    ))
}

/// POST /api/herb/formula - 新建药方
pub async fn create_formula(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateFormulaRequest>,
) -> Result<Rapi<FormulaResponse>, ApiError> {
    Ok(Rapi::chenggon(
        FormulaService::create(&state.db, data).await?,
    ))
}

/// PUT /api/herb/formula/{id} - 更新药方
pub async fn update_formula(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateFormulaRequest>,
) -> Result<Rapi<FormulaResponse>, ApiError> {
    Ok(Rapi::chenggon(
        FormulaService::update(&state.db, id, data).await?,
    ))
}

/// DELETE /api/herb/formula/{id} - 删除药方
pub async fn delete_formula(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    FormulaService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}
