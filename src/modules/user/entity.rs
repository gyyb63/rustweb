//! 用户管理扩展实体
//!
//! 对应 `sql/user_manage.sql` 新增的三张表：门店、用户扩展信息、登录日志。
//! 三张表均使用逻辑外键，实体层不声明任何物理关联关系。
//! 现有 `sys_user / sys_role / sys_user_role` 继续使用 `modules::auth::entity` 中的定义。

/// 门店表实体（sys_store）
pub mod sys_store {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;

    /// 门店表结构（表 sys_store）
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_store")]
    pub struct Model {
        /// 主键 id（自增）
        #[sea_orm(primary_key)]
        pub id: i32,
        /// 门店编码（唯一）
        pub store_code: String,
        /// 门店名称
        pub store_name: String,
        /// 门店地址
        pub address: Option<String>,
        /// 店长用户 id（逻辑外键 -> sys_user.id）
        pub manager_user_id: Option<i32>,
        /// 状态（0=启用，1=停用）
        pub status: i32,
        /// 创建时间
        pub create_time: DateTime<Utc>,
        /// 更新时间
        pub update_time: DateTime<Utc>,
    }

    /// 逻辑外键，不声明任何物理关联
    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// 用户扩展信息表实体（sys_user_profile）
pub mod sys_user_profile {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;

    /// 用户扩展信息表结构（表 sys_user_profile）
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_user_profile")]
    pub struct Model {
        /// 主键 id（自增）
        #[sea_orm(primary_key)]
        pub id: i32,
        /// 用户 id（逻辑外键 -> sys_user.id，一对一）
        pub user_id: i32,
        /// 所属门店 id（逻辑外键 -> sys_store.id，NULL 表示未分配）
        pub store_id: Option<i32>,
        /// 头像 URL
        pub avatar_url: Option<String>,
        /// 创建时间
        pub create_time: DateTime<Utc>,
        /// 更新时间
        pub update_time: DateTime<Utc>,
    }

    /// 逻辑外键，不声明任何物理关联
    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

/// 用户登录日志表实体（sys_user_login_log）
pub mod sys_user_login_log {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;

    /// 用户登录日志表结构（表 sys_user_login_log）
    ///
    /// 该表只追加不更新，login_time 兼作记录时间。
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_user_login_log")]
    pub struct Model {
        /// 主键 id（bigint 自增）
        #[sea_orm(primary_key)]
        pub id: i64,
        /// 用户 id（逻辑外键 -> sys_user.id；未知用户为 0）
        pub user_id: i32,
        /// 登录账号（冗余，便于审计）
        pub username: String,
        /// 登录时间
        pub login_time: DateTime<Utc>,
        /// 登录 IP
        pub ip: Option<String>,
        /// 客户端标识
        pub user_agent: Option<String>,
        /// 是否成功（0=失败，1=成功）
        pub success: i32,
        /// 失败原因
        pub fail_reason: Option<String>,
    }

    /// 逻辑外键，不声明任何物理关联
    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
