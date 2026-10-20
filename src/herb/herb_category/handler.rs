//! 分类 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::interceptors::{ApiError, AuthUser};
use crate::herb::herb_category::{model::*, service::CategoryService};
use crate::utils::{AppState, Rapi};
use crate::herb::common::IdPath;

/// POST /api/herb/category - 创建分类
pub async fn create_category(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateCategoryRequest>,
) -> Result<Rapi<CategoryResponse>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::create(&state.db, data).await?))
}

/// PUT /api/herb/category/:id - 更新分类
pub async fn update_category(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateCategoryRequest>,
) -> Result<Rapi<CategoryResponse>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/category/:id - 删除分类
pub async fn delete_category(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    CategoryService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/category/:id - 获取分类详情
pub async fn get_category(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<CategoryResponse>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/category - 分页列表
pub async fn list_category(
    State(state): State<AppState>,
    Query(params): Query<CategoryQueryParams>,
) -> Result<Rapi<crate::herb::common::PageResponse<CategoryResponse>>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::list(&state.db, params).await?))
}

/// GET /api/herb/category/tree - 树形结构 (全部启用)
pub async fn category_tree(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<CategoryTreeNode>>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::tree(&state.db).await?))
}

/// GET /api/herb/category/options - 全部分类选项 (扁平)
pub async fn category_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<CategoryOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::all_options(&state.db).await?))
}

/// PUT /api/herb/category/:id/sort - 更新排序
pub async fn update_category_sort(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<crate::herb::common::SortUpdateRequest>,
) -> Result<Rapi<CategoryResponse>, ApiError> {
    Ok(Rapi::chenggon(CategoryService::update_sort(&state.db, id, data.sort).await?))
}