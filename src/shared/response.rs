//! 统一响应包装
//!
//! 所有接口均以 `{code, msg, data}` 形状返回 JSON：
//! - code: 业务状态码（200 成功；400/401/403/404/500 错误），与 HTTP 状态码一致
//! - msg: 提示信息
//! - data: 业务数据（错误时为 null）

use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};

/// 统一响应包装结构体
#[derive(Deserialize, Serialize)]
pub struct Rapi<T> {
    code: Option<i32>,
    msg: Option<String>,
    data: Option<T>,
}

impl<T: Serialize> IntoResponse for Rapi<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

impl<T> Rapi<T> {
    /// 构造错误响应（默认状态码 500）
    /// - msg: 错误提示信息
    pub fn err(msg: &str) -> Rapi<T> {
        Self {
            msg: Some(msg.to_string()),
            code: Some(500),
            data: None,
        }
    }

    /// 构造指定状态码的错误响应
    /// - code: 业务/HTTP 状态码（如 400/401/403/404/500）
    /// - msg: 错误提示信息
    pub fn err_with_code(code: i32, msg: &str) -> Rapi<T> {
        Self {
            msg: Some(msg.to_string()),
            code: Some(code),
            data: None,
        }
    }

    /// 构造成功响应（状态码 200）
    /// - data: 业务数据
    pub fn chenggon(data: T) -> Rapi<T> {
        Self {
            msg: Some("成功".to_string()),
            data: Some(data),
            code: Some(200),
        }
    }
}
