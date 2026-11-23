//! 实体层：与数据库 sys_user_session 表对应的 Sea-ORM 实体
//!
//! 该表一个账号只有一行（user_id 唯一键），用于实现登录互斥：
//! 新登录覆盖旧会话，令牌中的 sid 与表中 session_id 不一致即判定被挤下线。
//!
//! 说明: `DeriveEntityModel` 会生成固定名称 `Entity / Model / ActiveModel / Column`，
//!       因此放进子模块避免与其他实体冲突。

/// 账号会话表实体（sys_user_session）
pub mod sys_user_session {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;

    /// 账号会话表结构（表 sys_user_session）
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_user_session")]
    pub struct Model {
        /// 主键 id（自增）
        #[sea_orm(primary_key)]
        pub id: i32,
        /// 用户 id（逻辑外键 -> sys_user.id）
        pub user_id: i32,
        /// 会话 ID（UUID v4，对应 JWT 的 sid 声明）
        pub session_id: String,
        /// 本次登录时间
        pub login_time: DateTime<Utc>,
        /// 会话过期时间（按 refresh 令牌有效期计算）
        pub expire_time: DateTime<Utc>,
        /// 登录 IP（允许为空）
        pub login_ip: Option<String>,
        /// 登录客户端标识（允许为空）
        pub user_agent: Option<String>,
        /// 创建时间
        pub create_time: DateTime<Utc>,
        /// 更新时间
        pub update_time: DateTime<Utc>,
    }

    /// 关联关系（当前表无外键关联，保持空实现）
    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
