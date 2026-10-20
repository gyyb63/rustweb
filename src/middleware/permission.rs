//! 请求侧·权限中间件
//!
//! 在已通过认证的受保护路由上做权限校验（RBAC）：
//! 权限数据（roles/permissions）在登录时写入 JWT Claims，
//! 本中间件只读取 Claims（请求期不查库），保证无状态与低延迟。

use axum::extract::{Request, State};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::Extension;

use crate::middleware::AuthUser;
use crate::shared::ApiError;

/// 权限策略
///
/// 值为角色编码（如 "admin"）或权限编码（如 "herb:manage"），
/// 通过 `from_fn_with_state` 随中间件状态注入（`&'static str`，编译期常量）。
#[derive(Clone, Copy)]
pub struct PermissionPolicy(pub &'static str);

/// 判断当前用户是否满足权限策略
/// - user: 由认证中间件注入的当前用户
/// - policy: 所需角色名或权限编码
/// - 返回: 满足任一条件即放行
///   1. permissions 含 "*"（超管全量权限）
///   2. roles 含 strategy
///   3. permissions 含 strategy
fn authorized(user: &AuthUser, policy: &str) -> bool {
    user.permissions.iter().any(|p| p == "*")
        || user.roles.iter().any(|r| r == policy)
        || user.permissions.iter().any(|p| p == policy)
}

/// 权限中间件（请求侧）
///
/// 放行条件: 用户 permissions 含 "*"（超管）|| 角色列表含策略 || 权限列表含策略；
/// 否则返回 403「权限不足」。
///
/// - policy: 通过 `from_fn_with_state` 传入的权限策略
/// - user: 由认证中间件注入的当前用户（本中间件必须挂在认证层内侧，
///   否则 Extension 提取失败）
/// - req: 原始请求
/// - next: 下游处理器
/// - 返回: 校验通过后下游构造的响应
pub async fn permission_middleware(
    State(policy): State<PermissionPolicy>,
    Extension(user): Extension<AuthUser>,
    req: Request,
    next: Next,
) -> Response {
    if !authorized(&user, policy.0) {
        return ApiError::Forbidden("权限不足".to_string()).into_response();
    }
    next.run(req).await
}