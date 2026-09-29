//! 认证模块数据结构（DTO）定义
//!
//! 包含登录/刷新/登出接口的请求体与响应体结构，与 HTTP 接口契约绑定。

use serde::{Deserialize, Serialize};

/// 用户登录请求
#[derive(Deserialize)]
pub struct LoginRequest {
    /// 用户名
    pub username: String,
    /// 密码（明文；服务端用 bcrypt 校验后即丢弃）
    pub password: String,
}

/// 用户注册请求（预留，当前未启用注册接口）
#[derive(Deserialize)]
pub struct RegisterRequest {
    /// 用户名
    pub username: String,
    /// 邮箱
    pub email: String,
    /// 密码
    pub password: String,
}

/// Token 相关请求（刷新/登出通用）
#[derive(Deserialize, Serialize)]
pub struct RefreshRequest {
    /// 令牌原串（refresh 接口传 refresh token，logout 接口传待注销的令牌）
    pub token: String,
}

/// 认证成功响应（刷新接口返回）
#[derive(Serialize)]
pub struct AuthResponse {
    /// 访问令牌 (JWT)
    pub access_token: String,
    /// 刷新令牌 (JWT)
    pub refresh_token: String,
    /// 令牌类型（固定为 "Bearer"）
    pub token_type: String,
    /// 访问令牌有效期（秒）
    pub expires_in: i64,
}

/// 登录成功响应（登录接口返回，含用户信息）
#[derive(Serialize)]
pub struct LoginResponse {
    /// 访问令牌 (JWT)
    pub access_token: String,
    /// 刷新令牌 (JWT)
    pub refresh_token: String,
    /// 令牌类型（固定为 "Bearer"）
    pub token_type: String,
    /// 访问令牌有效期（秒）
    pub expires_in: i64,
    /// 当前登录用户信息（含角色）
    pub user: UserResponse,
}

/// 用户信息响应
#[derive(Serialize)]
pub struct UserResponse {
    /// 用户 ID
    pub id: i32,
    /// 用户名
    pub username: String,
    /// 邮箱
    pub email: String,
    /// 角色编码列表（如 ["admin"]）
    pub roles: Vec<String>,
}