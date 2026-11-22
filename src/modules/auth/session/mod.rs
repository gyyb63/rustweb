//! 会话子模块：账号登录互斥（后登录踢掉先登录）
//!
//! - entity: sys_user_session 表对应的 Sea-ORM 实体
//! - repository: 会话的写入/查询/删除
//!
//! 说明: 本子模块只负责数据存储，会话校验逻辑放在认证中间件、
//!       刷新与登出服务中，避免与业务服务产生循环依赖。

pub mod entity;
pub mod repository;
