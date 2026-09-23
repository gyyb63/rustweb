use actix_web::HttpRequest;

use crate::error::ApiError;
use crate::utils::auth::verify_token;

use super::service::get_user_permission_ctx;

pub fn bearer_token(req: &HttpRequest) -> Result<String, ApiError> {
    let header = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| ApiError::unauthorized("缺少认证信息"))?;
    header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(|s| s.to_string())
        .ok_or_else(|| ApiError::unauthorized("认证头格式错误"))
}

/// 从 Authorization: Bearer <token> 中解析出当前用户 id。
/// 认证失败一律返回 401，与 Python 版语义一致（不允许区分 token 缺失/无效）。
pub fn current_user_id(req: &HttpRequest) -> Result<i32, ApiError> {
    let token = bearer_token(req)?;
    verify_token(&token)
        .map(|c| c.id)
        .ok_or_else(|| ApiError::unauthorized("token 无效或已过期"))
}

/// 权限依赖：任一权限命中即放行（RBAC），admin 角色全量放行。
pub async fn require_any(
    db: &sea_orm::DatabaseConnection,
    user_id: i32,
    perms: &[&str],
) -> Result<(), ApiError> {
    let (roles, granted) = get_user_permission_ctx(db, user_id).await?;
    match granted {
        None => Ok(()),
        Some(granted) => {
            if perms.iter().any(|p| granted.contains(*p)) {
                Ok(())
            } else if roles.is_empty() {
                Err(ApiError::forbidden("当前用户未分配任何角色"))
            } else {
                Err(ApiError::forbidden("权限不足"))
            }
        }
    }
}