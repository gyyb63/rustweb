//! 请求侧·认证拦截器
//!
//! 在受保护路由上验证访问令牌（JWT）：
//! 提取 Bearer → 黑名单检查 → 解码验签（区分过期/无效）→ 类型校验 → 注入 AuthUser。

use axum::extract::{Request, State};
use axum::http::header;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::interceptors::ApiError;
use crate::utils::{jwt, TokenBlacklist};

/// 认证通过后的当前用户信息
///
/// 由认证拦截器注入请求扩展（Extension），供下游权限拦截器与 handler 提取。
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

/// 认证拦截器（请求侧）
///
/// 处理流程:
/// 1. 提取 Bearer 令牌，缺失/格式错误 → 401
/// 2. 黑名单检查（先于解码，登出后立即失效）→ 401「令牌已注销」
/// 3. 解码验签: 过期（ExpiredSignature）→ 401「令牌已过期」；其他错误 → 401「令牌无效」
/// 4. 类型校验: 仅接受 "access" 令牌 → 401「令牌类型错误」
/// 5. 通过后将 AuthUser 注入请求扩展并放行
///
/// - blacklist: 通过 `from_fn_with_state` 传入的令牌黑名单（与登出处理共享同一份实例）
/// - req: 原始请求（可修改，用于注入扩展）
/// - next: 下游处理器（权限拦截器或 handler）
/// - 返回: 下游处理后构造的响应
pub async fn auth_middleware(
    State(blacklist): State<TokenBlacklist>,
    mut req: Request,
    next: Next,
) -> Response {
    // 1) 提取 Bearer 令牌
    let token = match extract_bearer_token(req.headers()) {
        Ok(t) => t,
        Err(e) => return e.into_response(),
    };

    // 2) 黑名单检查（先于验签，已注销令牌直接拒绝）
    if blacklist.contains(&token).await {
        return ApiError::Unauthorized("令牌已注销".to_string()).into_response();
    }

    // 3) 解码验签（含过期校验，leeway 已置 0）
    let secret = crate::myconfig::get_config().getjwtconfig().get_secret().clone();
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

    // 5) 注入当前用户信息（下游通过 Extension<AuthUser> 提取）
    req.extensions_mut().insert(AuthUser {
        user_id: claims.sub,
        username: claims.username,
        roles: claims.roles,
        permissions: claims.permissions,
    });

    next.run(req).await
}