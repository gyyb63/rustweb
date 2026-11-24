//! HTTP 中间件（横切关注点）
//!
//! - auth:       认证（JWT 校验、过期/注销处理、注入 AuthUser）
//! - permission: 权限（RBAC 校验，策略由路由层按需配置）
//! - request_log: 请求日志与耗时统计

pub mod auth;
pub mod permission;
pub mod request_log;

pub use auth::{auth_middleware, extract_bearer_token, verify_access_token, AuthUser};
pub use permission::{permission_middleware, PermissionPolicy};
pub use request_log::request_logger;
