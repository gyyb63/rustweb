//! 用户管理数据结构（DTO）
//!
//! 用户主体数据来自现有 `sys_user / sys_role / sys_user_role` 三表，
//! 门店 / 最近登录来自本模块新增的三张扩展表；本文件只定义 HTTP 契约。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size};

/// 用户列表查询参数
///
/// 分页参数平铺（不使用 `#[serde(flatten)]`），以兼容 axum 的 `serde_urlencoded`。
#[derive(Debug, Deserialize, Clone)]
pub struct UserListQuery {
    /// 页码（从 1 开始）
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 关键词（匹配姓名 / 账号 / 手机号）
    pub keyword: Option<String>,
    /// 角色 ID 筛选
    pub role_id: Option<i32>,
    /// 门店 ID 筛选
    pub store_id: Option<i32>,
    /// 状态筛选：1=启用，0=禁用；不传表示全部
    pub status: Option<i32>,
}

impl UserListQuery {
    /// 计算 SQL OFFSET
    pub fn offset(&self) -> u64 {
        (self.page.saturating_sub(1)) * self.page_size
    }

    /// 计算 SQL LIMIT（单页最多 100 条）
    pub fn limit(&self) -> u64 {
        self.page_size.min(100)
    }
}

/// 用户列表 / 详情行
#[derive(Debug, Serialize)]
pub struct UserListItem {
    /// 用户 ID
    pub id: i32,
    /// 真实姓名
    pub name: String,
    /// 登录账号
    pub username: String,
    /// 邮箱
    pub email: String,
    /// 手机号
    pub phone: String,
    /// 角色 ID
    pub role_id: i32,
    /// 角色编码（如 admin / user / herb_manager）
    pub role_code: String,
    /// 角色名称（如 超级管理员 / 普通用户）
    pub role_name: String,
    /// 门店 ID（NULL 表示未分配）
    pub store_id: Option<i32>,
    /// 门店名称（未分配为空串）
    pub store_name: String,
    /// 状态：1=启用，0=禁用
    pub status: i32,
    /// 最近一次成功登录时间（无记录为 null）
    pub last_login: Option<DateTime<Utc>>,
    /// 创建时间
    pub create_time: DateTime<Utc>,
}

/// 新增用户请求
#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    /// 登录账号（唯一）
    pub username: String,
    /// 初始密码（明文，服务端 bcrypt 哈希后落库）
    pub password: String,
    /// 真实姓名
    pub name: String,
    /// 邮箱
    pub email: Option<String>,
    /// 手机号
    pub phone: Option<String>,
    /// 角色 ID
    pub role_id: i32,
    /// 门店 ID（不传表示未分配）
    pub store_id: Option<i32>,
}

/// 更新用户请求
///
/// 登录账号不允许修改；角色为单角色模型，更新时整体替换关联记录。
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    /// 真实姓名
    pub name: String,
    /// 邮箱
    pub email: Option<String>,
    /// 手机号
    pub phone: Option<String>,
    /// 角色 ID
    pub role_id: i32,
    /// 门店 ID（不传表示未分配）
    pub store_id: Option<i32>,
}

/// 重置密码请求
#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    /// 新密码（明文）
    pub password: String,
}

/// 用户状态更新请求
///
/// 注意：与通用的 `StatusUpdateRequest`（0=启用,1=停用）语义相反，
/// `sys_user.status` 遵循既有约定：1=正常，其他=禁用。
#[derive(Debug, Deserialize)]
pub struct UserStatusUpdateRequest {
    /// 1=启用，0=禁用
    pub status: i32,
}

/// 门店下拉选项
#[derive(Debug, Serialize)]
pub struct StoreOption {
    /// 门店 ID
    pub id: i32,
    /// 门店编码
    pub store_code: String,
    /// 门店名称
    pub store_name: String,
}

/// 角色下拉选项
#[derive(Debug, Serialize)]
pub struct RoleOption {
    /// 角色 ID
    pub id: i32,
    /// 角色编码
    pub role_code: String,
    /// 角色名称
    pub role_name: String,
}

/// 登录日志写入参数（供认证模块在登录结束后调用）
#[derive(Debug)]
pub struct LoginLogInput {
    /// 登录账号（按此反查用户 ID；未知用户记为 0）
    pub username: String,
    /// 是否登录成功
    pub success: bool,
    /// 失败原因（成功时为 None）
    pub fail_reason: Option<String>,
    /// 登录 IP
    pub ip: Option<String>,
    /// 客户端标识
    pub user_agent: Option<String>,
}
