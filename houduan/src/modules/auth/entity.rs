//! 实体层：与数据库 sys_user / sys_role / sys_user_role 三张表一一对应的 Sea-ORM 实体
//!
//! 说明: `DeriveEntityModel` 宏会在其所在模块作用域内生成固定名称
//!       `Entity / Model / ActiveModel / Column`，因此三个实体拆分为三个
//!       子模块以避免命名冲突。使用方式: `entity::sys_user::Entity` 等。

/// 用户表实体（sys_user）
pub mod sys_user {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    /// 用户表结构（表 sys_user）
    ///
    /// 注意: 建表脚本中除主键外的列均未加 NOT NULL，
    /// 因此密码/邮箱/手机号/状态/姓名等允许为空的列统一声明为 `Option`，
    /// 避免数据库存在 NULL 值时 Sea-ORM 报 "Missing value for column" 映射错误。
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "sys_user")]
    pub struct Model {
        /// 主键 id（自增）
        #[sea_orm(primary_key)]
        pub id: i32,
        /// 用户名（唯一）
        pub username: String,
        /// 密码（bcrypt 哈希串；库表列名为 password；NULL 视为无凭据，登录时拒绝）
        #[sea_orm(column_name = "password")]
        pub password_hash: Option<String>,
        /// 邮箱（唯一，允许为空）
        pub email: Option<String>,
        /// 手机号（唯一，允许为空）
        pub phone: Option<String>,
        /// 账号状态（1=正常，其他=禁用；NULL 视为禁用）
        pub status: Option<i32>,
        /// 真实姓名（允许为空）
        pub name: Option<String>,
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

/// 角色表实体（sys_role）
pub mod sys_role {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    /// 角色表结构（表 sys_role）
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "sys_role")]
    pub struct Model {
        /// 主键 id（自增）
        #[sea_orm(primary_key)]
        pub id: i32,
        /// 角色编码（唯一，如 admin/user/herb_manager；库表列名为 roleCode）
        #[sea_orm(column_name = "roleCode")]
        pub role_code: String,
        /// 角色名称（库表列名为 roleName）
        #[sea_orm(column_name = "roleName")]
        pub role_name: String,
        /// 角色描述
        pub description: String,
        /// 权限编码（逗号分隔；admin 为 "*" 表示全量权限）
        pub permissions: String,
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

/// 用户-角色关联表实体（sys_user_role）
pub mod sys_user_role {
    use chrono::{DateTime, Utc};
    use sea_orm::entity::prelude::*;
    use serde::{Deserialize, Serialize};

    /// 用户-角色关联表结构（表 sys_user_role）
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "sys_user_role")]
    pub struct Model {
        /// 主键 id（自增）
        #[sea_orm(primary_key)]
        pub id: i32,
        /// 用户 id（库表列名为 userId）
        #[sea_orm(column_name = "userId")]
        pub user_id: i32,
        /// 角色 id（库表列名为 roleId）
        #[sea_orm(column_name = "roleId")]
        pub role_id: i32,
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