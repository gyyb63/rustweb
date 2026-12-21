//! 业务模块聚合
//!
//! 每个子目录是一个业务域，内部保持六件套：
//! entity / repository / model / service / handler / mod。
//! 新增业务域只需在这里声明，并在 `app.rs` 中挂载路由。

pub mod auth;
pub mod herb;
pub mod user;
pub mod user1;
