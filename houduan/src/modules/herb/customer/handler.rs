//! 客户 HTTP 处理器

use axum::{Extension, Json, extract::{Path, Query, State}};
use crate::middleware::AuthUser;
use crate::modules::herb::customer::{model::*, service::CustomerService};
use crate::shared::{ApiError, AppState, IdPath, Rapi};

/// POST /api/herb/customer - 创建客户
pub async fn create_customer(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateCustomerRequest>,
) -> Result<Rapi<CustomerResponse>, ApiError> {
    Ok(Rapi::chenggon(CustomerService::create(&state.db, data).await?))
}

/// PUT /api/herb/customer/:id - 更新客户
pub async fn update_customer(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateCustomerRequest>,
) -> Result<Rapi<CustomerResponse>, ApiError> {
    Ok(Rapi::chenggon(CustomerService::update(&state.db, id, data).await?))
}

/// DELETE /api/herb/customer/:id - 删除客户
pub async fn delete_customer(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<()>, ApiError> {
    CustomerService::delete(&state.db, id).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/herb/customer/:id - 获取客户详情
pub async fn get_customer(
    State(state): State<AppState>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<CustomerResponse>, ApiError> {
    Ok(Rapi::chenggon(CustomerService::get_by_id(&state.db, id).await?))
}

/// GET /api/herb/customer - 分页列表
pub async fn list_customer(
    State(state): State<AppState>,
    Query(params): Query<CustomerQueryParams>,
) -> Result<Rapi<crate::shared::PageResponse<CustomerResponse>>, ApiError> {
    Ok(Rapi::chenggon(CustomerService::list(&state.db, params).await?))
}

/// GET /api/herb/customer/options - 全部客户选项 (下拉用)
pub async fn customer_options(
    State(state): State<AppState>,
) -> Result<Rapi<Vec<CustomerOptionResponse>>, ApiError> {
    Ok(Rapi::chenggon(CustomerService::all_options(&state.db).await?))
}
