//! 统一错误处理（错误统一捕获核心）
//!
//! `ApiError` 是贯穿 handler / service / 中间件三层的统一业务错误类型：
//! - service 层将数据库错误等映射为 `ApiError`
//! - handler 返回 `Result<Rapi<T>, ApiError>`，由 axum 的 `Result` 响应实现
//!   自动将 `Err` 分支映射为正确的 HTTP 状态码 + 统一 JSON 结构
//! - 中间件内部直接调用 `ApiError::into_response()` 短路返回

use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use super::response::Rapi;

/// 统一 API 错误枚举
///
/// 每种变体对应一个 HTTP 状态码，错误响应体统一为 `{code, msg, data:null}`。
#[derive(Debug)]
pub enum ApiError {
    /// 400: 请求参数错误、请求体格式非法等客户端错误
    BadRequest(String),
    /// 401: 未认证——令牌缺失、无效、已过期或已注销
    Unauthorized(String),
    /// 401: 会话冲突——账号已在其他设备登录（令牌 sid 与服务端会话不一致）
    ///
    /// 与其他 401 的区别: 响应额外携带 `X-Auth-Reason: session-conflict` 头，
    /// 便于前端跳过 refresh 直接提示"被挤下线"。
    SessionConflict(String),
    /// 403: 已认证但无权限（权限不足/账号被禁用）
    Forbidden(String),
    /// 404: 目标资源不存在
    NotFound(String),
    /// 429: 请求过于频繁（如登录失败次数超限）
    TooManyRequests(String),
    /// 500: 服务端内部错误（数据库异常、任务执行失败等）
    Internal(String),
}

impl ApiError {
    /// 返回错误对应的业务状态码（与 HTTP 状态码一致）
    /// - 返回: 400/401/403/404/429/500
    pub fn code(&self) -> i32 {
        match self {
            ApiError::BadRequest(_) => 400,
            ApiError::Unauthorized(_) => 401,
            ApiError::SessionConflict(_) => 401,
            ApiError::Forbidden(_) => 403,
            ApiError::NotFound(_) => 404,
            ApiError::TooManyRequests(_) => 429,
            ApiError::Internal(_) => 500,
        }
    }

    /// 返回错误提示信息
    pub fn msg(&self) -> &str {
        match self {
            ApiError::BadRequest(m)
            | ApiError::Unauthorized(m)
            | ApiError::SessionConflict(m)
            | ApiError::Forbidden(m)
            | ApiError::NotFound(m)
            | ApiError::TooManyRequests(m)
            | ApiError::Internal(m) => m,
        }
    }

    /// 将错误转换为统一响应包装 Rapi<T>
    /// - 返回: 携带错误码与提示信息的 Rapi（data 为 None）
    pub fn to_raphi<T>(&self) -> Rapi<T> {
        Rapi::err_with_code(self.code(), self.msg())
    }
}

/// 判断数据库错误是否为唯一键冲突
///
/// 用于把“并发写入撞唯一索引”从 500 收敛为业务 400，
/// 例如订单号、库存 `(material_id, batch_no)`、检验单号等唯一约束。
pub fn is_unique_violation(err: &sea_orm::DbErr) -> bool {
    matches!(
        err.sql_err(),
        Some(sea_orm::SqlErr::UniqueConstraintViolation(_))
    )
}

/// 数据库错误 → 统一错误（记日志并映射为 500 内部错误，不向客户端暴露细节）
impl From<sea_orm::DbErr> for ApiError {
    fn from(e: sea_orm::DbErr) -> Self {
        tracing::error!("数据库错误: {:?}", e);
        ApiError::Internal("服务器内部错误".to_string())
    }
}

/// HTTP 响应实现：错误响应为 `StatusCode + 统一 JSON {code, msg, data:null}`
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            ApiError::BadRequest(_) => StatusCode::BAD_REQUEST,
            ApiError::Unauthorized(_) | ApiError::SessionConflict(_) => StatusCode::UNAUTHORIZED,
            ApiError::Forbidden(_) => StatusCode::FORBIDDEN,
            ApiError::NotFound(_) => StatusCode::NOT_FOUND,
            ApiError::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            ApiError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let code = self.code();
        let msg = self.msg().to_string();
        let mut response = (status, Json(Rapi::<()>::err_with_code(code, &msg))).into_response();
        // 会话冲突附加专用响应头，前端据此跳过令牌刷新并给出"被挤下线"提示
        if let ApiError::SessionConflict(_) = self {
            response.headers_mut().insert(
                HeaderName::from_static("x-auth-reason"),
                HeaderValue::from_static("session-conflict"),
            );
        }
        response
    }
}