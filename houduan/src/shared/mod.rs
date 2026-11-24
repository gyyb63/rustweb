//! 共享内核
//!
//! 存放跨业务模块复用的基础设施类型：统一响应、统一错误、全局状态、
//! JWT 工具、分页与通用请求参数。这里不放任何业务规则。

pub mod error;
pub mod jwt;
pub mod login_guard;
pub mod money;
pub mod order_code;
pub mod pagination;
pub mod request;
pub mod response;
pub mod state;
pub mod validation;

pub use error::{is_unique_violation, ApiError};
pub use login_guard::LoginGuard;
pub use pagination::{PageParams, PageResponse};
pub use request::{BatchIdsRequest, IdPath, SortUpdateRequest, StatusUpdateRequest};
pub use response::Rapi;
pub use state::{AppState, ChatEvent, ChatHub, TokenBlacklist};
