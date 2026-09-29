//! 拦截器模块（横切关注点集中管理）
//!
//! 所有拦截器（axum 中间件）代码统一组织在本目录：
//! - auth:       认证拦截器（JWT 校验、令牌过期/注销处理、当前用户注入）
//! - permission: 权限拦截器（RBAC 校验，策略由路由层按需配置）
//! - response:   响应拦截器（请求日志、耗时统计）
//! - error:      统一错误类型（拦截器与业务层共用的错误捕获与统一出口）

pub mod auth;
pub mod error;
pub mod permission;
pub mod response;

pub use auth::{extract_bearer_token, AuthUser};
pub use error::ApiError;
pub use permission::PermissionPolicy;
pub use response::request_logger;