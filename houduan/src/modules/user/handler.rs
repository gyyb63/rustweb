//! 用户管理 HTTP 处理器
//!
//! 所有接口均为 admin-only：由 `mod.rs` 统一挂认证 + 权限中间件。

use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    Extension, Json,
};

use crate::middleware::AuthUser;
use crate::modules::user::model::{
    CreateUserRequest, LoginLogInput, ResetPasswordRequest, RoleOption, StoreOption,
    UpdateUserRequest, UserListItem, UserListQuery, UserStatusUpdateRequest,
};
use crate::modules::user::service::UserService;
use crate::shared::{ApiError, AppState, IdPath, PageResponse, Rapi};

/// GET /api/admin/users - 用户分页列表
pub async fn list_users(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Query(query): Query<UserListQuery>,
) -> Result<Rapi<PageResponse<UserListItem>>, ApiError> {
    Ok(Rapi::chenggon(UserService::list(&state.db, &query).await?))
}

/// GET /api/admin/users/{id} - 用户详情
pub async fn get_user(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
) -> Result<Rapi<UserListItem>, ApiError> {
    Ok(Rapi::chenggon(UserService::get_detail(&state.db, id).await?))
}

/// POST /api/admin/users - 新增用户
pub async fn create_user(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Json(data): Json<CreateUserRequest>,
) -> Result<Rapi<UserListItem>, ApiError> {
    Ok(Rapi::chenggon(UserService::create(&state.db, data).await?))
}

/// PUT /api/admin/users/{id} - 更新用户
pub async fn update_user(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UpdateUserRequest>,
) -> Result<Rapi<UserListItem>, ApiError> {
    Ok(Rapi::chenggon(
        UserService::update(&state.db, id, data).await?,
    ))
}

/// POST /api/admin/users/{id}/reset-password - 重置密码
pub async fn reset_password(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<ResetPasswordRequest>,
) -> Result<Rapi<()>, ApiError> {
    UserService::reset_password(&state.db, &state.login_guard, id, data).await?;
    Ok(Rapi::chenggon(()))
}

/// PUT /api/admin/users/{id}/status - 启用 / 停用用户
pub async fn update_status(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(IdPath { id }): Path<IdPath>,
    Json(data): Json<UserStatusUpdateRequest>,
) -> Result<Rapi<()>, ApiError> {
    UserService::update_status(&state.db, id, user.user_id, data).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /api/admin/stores/options - 门店下拉选项
pub async fn store_options(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<Rapi<Vec<StoreOption>>, ApiError> {
    Ok(Rapi::chenggon(UserService::store_options(&state.db).await?))
}

/// GET /api/admin/roles/options - 角色下拉选项
pub async fn role_options(
    State(state): State<AppState>,
    Extension(_user): Extension<AuthUser>,
) -> Result<Rapi<Vec<RoleOption>>, ApiError> {
    Ok(Rapi::chenggon(UserService::role_options(&state.db).await?))
}

/// 从请求头提取客户端 IP（兼容反向代理）
///
/// 优先取 `X-Forwarded-For` 第一段，其次 `X-Real-IP`；都没有则返回 None。
/// 表字段为 `varchar(50)`，超长（如伪造头）按字符截断，避免日志写入失败。
pub(crate) fn client_ip(headers: &HeaderMap) -> Option<String> {
    for name in ["x-forwarded-for", "x-real-ip"] {
        if let Some(value) = headers.get(name).and_then(|v| v.to_str().ok()) {
            let ip = value
                .split(',')
                .next()
                .unwrap_or_default()
                .trim()
                .chars()
                .take(50)
                .collect::<String>();
            if !ip.is_empty() {
                return Some(ip);
            }
        }
    }
    None
}

/// 从请求头提取 User-Agent，按表字段长度截断为 500 字符
pub(crate) fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.chars().take(500).collect())
        .filter(|v: &String| !v.is_empty())
}

/// 记录一次登录结果（供认证模块在登录接口调用）
///
/// IP / User-Agent 从请求头提取；日志写入为 best-effort，失败不影响登录。
pub async fn record_login_from_headers(
    state: &AppState,
    headers: &HeaderMap,
    username: &str,
    success: bool,
    fail_reason: Option<String>,
) {
    UserService::record_login_log(
        &state.db,
        LoginLogInput {
            username: username.to_string(),
            success,
            fail_reason,
            ip: client_ip(headers),
            user_agent: user_agent(headers),
        },
    )
    .await;
}
