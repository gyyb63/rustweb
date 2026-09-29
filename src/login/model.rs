//! 认证模块数据结构定义
//!
//! 包含请求体、响应体和错误响应的结构体。

use serde::{Deserialize, Serialize};
/// 用户登录请求
#[derive(Deserialize)]
pub struct LoginRequest {
    /// 用户名或邮箱
    pub username: String,
    /// 密码
    pub password: String,
}

/// 用户注册请求
#[derive(Deserialize)]
pub struct RegisterRequest {
    /// 用户名
    pub username: String,
    /// 邮箱
    pub email: String,
    /// 密码
    pub password: String,
}

/// Token 刷新请求
#[derive(Deserialize,Serialize)]
pub struct RefreshRequest {
    /// 刷新 Token
    pub token: String,
}

/// 认证成功响应
#[derive(Serialize)]
pub struct AuthResponse {
    /// 访问 Token (JWT)
    pub access_token: String,
    /// 刷新 Token
    pub refresh_token: String,
    /// Token 类型 (固定为 "Bearer")
    pub token_type: String,
    /// 访问 Token 过期时间 (秒)
    pub expires_in: i64,
}

/// 用户信息响应
#[derive(Serialize)]
pub struct UserResponse {
    /// 用户 ID
    pub id: i64,
    /// 用户名
    pub username: String,
    /// 邮箱
    pub email: String,
}

/// 错误响应
#[derive(Serialize)]
pub struct ErrorResponse {
    /// 错误代码
    pub error: String,
    /// 错误描述
    pub message: String,
}