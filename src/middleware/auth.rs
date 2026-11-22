//! 请求侧·认证中间件
//!
//! 在受保护路由上验证访问令牌（JWT）：
//! 提取 Bearer → 黑名单检查 → 解码验签（区分过期/无效）→ 类型校验
//! → 账号存在/启用状态校验 → 会话互斥校验 → 注入 AuthUser。
//!
//! 账号状态校验每个请求查一次 `sys_user.status`（主键查询），
//! 换取“禁用账号后旧令牌立即失效”的安全保证。
//! 会话校验读取 `sys_user_session`：令牌中的 sid 与服务端当前会话不一致时
//! 返回 401 会话冲突（携带 `X-Auth-Reason: session-conflict`），
//! 实现"后登录踢掉先登录"。

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::modules::auth::repository::UserRepository;
use crate::modules::auth::session::repository::SessionRepository;
use crate::shared::{jwt, ApiError, AppState};

/// 认证通过后的当前用户信息
///
/// 由认证中间件注入请求扩展（Extension），供下游权限中间件与 handler 提取。
#[derive(Clone, Debug)]
pub struct AuthUser {
    /// 用户 id
    pub user_id: i32,
    /// 用户名
    pub username: String,
    /// 角色编码列表
    pub roles: Vec<String>,
    /// 权限编码列表（admin 为 ["*"]）
    pub permissions: Vec<String>,
}

/// 从请求头提取 Bearer 令牌
/// - headers: 请求头集合
/// - 返回: 成功返回令牌原串；缺少 Authorization 头或格式错误返回 Unauthorized
pub fn extract_bearer_token(headers: &axum::http::HeaderMap) -> Result<String, ApiError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::Unauthorized("缺少认证令牌".to_string()))?;

    // 规范格式 "Bearer <token>"，scheme 大小写不敏感
    let mut parts = value.splitn(2, ' ');
    match (parts.next(), parts.next()) {
        (Some(scheme), Some(token)) if scheme.eq_ignore_ascii_case("Bearer") && !token.trim().is_empty() => {
            Ok(token.trim().to_string())
        }
        _ => Err(ApiError::Unauthorized("认证头格式错误".to_string())),
    }
}

/// 认证中间件（请求侧）
///
/// 处理流程:
/// 1. 提取 Bearer 令牌，缺失/格式错误 → 401
/// 2. 黑名单检查（先于解码，登出后立即失效）→ 401「令牌已注销」
/// 3. 解码验签: 过期（ExpiredSignature）→ 401「令牌已过期」；其他错误 → 401「令牌无效」
/// 4. 类型校验: 仅接受 "access" 令牌 → 401「令牌类型错误」
/// 5. 账号状态校验: 用户不存在 → 401；已禁用/状态为 NULL → 403
/// 6. 会话互斥校验: sid 与服务端会话不一致/会话缺失 → 401 会话冲突
/// 7. 通过后将 AuthUser 注入请求扩展并放行
///
/// - state: 通过 `from_fn_with_state` 传入的应用状态（数据库 + 令牌黑名单）
/// - req: 原始请求（可修改，用于注入扩展）
/// - next: 下游处理器（权限中间件或 handler）
/// - 返回: 下游处理后构造的响应
pub async fn auth_middleware(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    // 1) 提取 Bearer 令牌
    let token = match extract_bearer_token(req.headers()) {
        Ok(t) => t,
        Err(e) => return e.into_response(),
    };

    // 2) 黑名单检查（先于验签，已注销令牌直接拒绝）
    if state.token_blacklist.contains(&token).await {
        return ApiError::Unauthorized("令牌已注销".to_string()).into_response();
    }

    // 3) 解码验签（含过期校验，leeway 已置 0）
    let secret = crate::config::get_config().get_jwt_config().get_secret().clone();
    let claims = match jwt::decode_token(&token, secret.as_bytes()) {
        Ok(c) => c,
        Err(e) => {
            use jsonwebtoken::errors::ErrorKind;
            let err = match e.kind() {
                ErrorKind::ExpiredSignature => ApiError::Unauthorized("令牌已过期".to_string()),
                _ => ApiError::Unauthorized("令牌无效".to_string()),
            };
            return err.into_response();
        }
    };

    // 4) 类型校验: 仅接受 access 令牌
    if claims.typ != "access" {
        return ApiError::Unauthorized("令牌类型错误".to_string()).into_response();
    }

    // 5) 账号状态校验: 禁用账号的旧 access 令牌立即失效
    //    令牌本身仍在有效期内，但每次请求都以数据库状态为准。
    match UserRepository::find_status_by_id(&state.db, claims.sub).await {
        Ok(Some(Some(1))) => {}
        Ok(Some(_)) => {
            return ApiError::Forbidden("账号已禁用".to_string()).into_response();
        }
        Ok(None) => {
            return ApiError::Unauthorized("用户不存在或已被删除".to_string()).into_response();
        }
        Err(e) => {
            tracing::error!(user_id = claims.sub, "认证阶段查询用户状态失败: {:?}", e);
            return ApiError::Internal("服务器内部错误".to_string()).into_response();
        }
    }

    // 6) 会话互斥校验: 账号在其他设备重新登录后，服务端会话记录被覆盖，
    //    旧令牌的 sid 与表中 session_id 不再匹配 → 401 会话冲突。
    match SessionRepository::find_by_user_id(&state.db, claims.sub).await {
        Ok(Some(session)) => {
            if session.session_id != claims.sid {
                return ApiError::SessionConflict("账号已在其他设备登录，请重新登录".to_string())
                    .into_response();
            }
            if session.expire_time <= chrono::Utc::now() {
                return ApiError::Unauthorized("会话已过期，请重新登录".to_string()).into_response();
            }
        }
        Ok(None) => {
            return ApiError::SessionConflict("会话已失效，请重新登录".to_string()).into_response();
        }
        Err(e) => {
            tracing::error!(user_id = claims.sub, "认证阶段查询会话失败: {:?}", e);
            return ApiError::Internal("服务器内部错误".to_string()).into_response();
        }
    }

    // 7) 注入当前用户信息（下游通过 Extension<AuthUser> 提取）
    req.extensions_mut().insert(AuthUser {
        user_id: claims.sub,
        username: claims.username,
        roles: claims.roles,
        permissions: claims.permissions,
    });

    next.run(req).await
}