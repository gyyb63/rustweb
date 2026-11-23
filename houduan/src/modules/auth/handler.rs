//! HTTP 处理器层（Handler）
//!
//! 职责: 提取请求参数 → 调用 service 层 → 包装为统一响应 Rapi。
//! 错误按 ApiError 原样上抛（Result 的 Err 分支），
//! 由 axum 的 `Result<T, E>: IntoResponse` 实现映射为对应 HTTP 状态码。

use axum::extract::State;
use axum::http::HeaderMap;
use axum::{Extension, Json};

use crate::middleware::AuthUser;
use crate::modules::auth::model::{AuthResponse, LoginRequest, LoginResponse, RefreshRequest, UserResponse};
use crate::modules::auth::repository::UserRepository;
use crate::modules::auth::service::{login_service, logout_service, refresh_service};
use crate::shared::{ApiError, AppState, Rapi};

/// POST /auth/login 登录接口（公开）
/// - 参数: 用户名与密码（JSON 请求体）
/// - 返回: 成功时 Rapi<LoginResponse>（令牌对 + 用户信息）
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(data): Json<LoginRequest>,
) -> Result<Rapi<LoginResponse>, ApiError> {
    // 登录结果同时写入登录日志（best-effort），账号用于反查用户 ID
    let username = data.username.trim().to_string();
    // 客户端信息同时写入登录日志与会话表，便于排查"被挤下线"的来源
    let login_ip = crate::modules::user::handler::client_ip(&headers);
    let user_agent = crate::modules::user::handler::user_agent(&headers);
    let result = login_service(&state.db, &state.login_guard, data, login_ip, user_agent).await;
    match &result {
        Ok(_) => {
            crate::modules::user::handler::record_login_from_headers(
                &state, &headers, &username, true, None,
            )
            .await;
        }
        Err(e) => {
            crate::modules::user::handler::record_login_from_headers(
                &state,
                &headers,
                &username,
                false,
                Some(e.msg().to_string()),
            )
            .await;
        }
    }
    Ok(Rapi::chenggon(result?))
}

/// POST /auth/refresh 令牌刷新接口（公开）
/// - 参数: refresh token（JSON 请求体）
/// - 返回: 成功时 Rapi<AuthResponse>（新的令牌对）
pub async fn refresh(
    State(state): State<AppState>,
    Json(data): Json<RefreshRequest>,
) -> Result<Rapi<AuthResponse>, ApiError> {
    Ok(Rapi::chenggon(
        refresh_service(&state.db, &state.token_blacklist, data).await?,
    ))
}

/// POST /auth/logout 登出接口（受认证中间件保护）
/// - 参数: 待注销的令牌（JSON 请求体）
/// - 返回: 成功时 Rapi<()>；此后该令牌无法再通过认证
pub async fn logout(
    State(state): State<AppState>,
    Json(data): Json<RefreshRequest>,
) -> Result<Rapi<()>, ApiError> {
    logout_service(&state.db, &state.token_blacklist, data).await?;
    Ok(Rapi::chenggon(()))
}

/// GET /auth/me 当前用户信息接口（受认证中间件保护）
/// - user: 由认证中间件注入的当前登录用户（Extension）
/// - 返回: 用户信息（含角色；邮箱从数据库补齐）
pub async fn me(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
) -> Result<Rapi<UserResponse>, ApiError> {
    // 从数据库补齐邮箱等实体字段
    let db_user = UserRepository::find_by_id(&state.db, user.user_id)
        .await?
        .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;
    Ok(Rapi::chenggon(UserResponse {
        id: user.user_id,
        username: user.username,
        email: db_user.email.unwrap_or_default(),
        roles: user.roles,
    }))
}

/// GET /auth/admin-only 权限验证演示接口（受认证 + 权限中间件保护）
/// - user: 由认证中间件注入的当前登录用户
/// - 返回: 仅 admin 角色（或拥有 "*" 权限）可访问
pub async fn admin_only(Extension(user): Extension<AuthUser>) -> Result<Rapi<String>, ApiError> {
    Ok(Rapi::chenggon(format!(
        "你好，{}，你拥有 admin 权限",
        user.username
    )))
}