use sea_orm::entity::prelude::*;

pub mod user {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_user")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        pub username: String,
        pub password: String,
        pub email: Option<String>,
        pub phone: Option<String>,
        pub status: i32,
        pub name: String,
        pub create_time: DateTime,
        pub update_time: DateTime,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod role {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_role")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "roleCode")]
        pub role_code: String,
        #[sea_orm(column_name = "roleName")]
        pub role_name: String,
        pub description: Option<String>,
        pub permissions: String,
        pub create_time: DateTime,
        pub update_time: DateTime,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod user_role {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
    #[sea_orm(table_name = "sys_user_role")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "userId")]
        pub user_id: i32,
        #[sea_orm(column_name = "roleId")]
        pub role_id: i32,
        pub create_time: DateTime,
        pub update_time: DateTime,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub type User = user::Model;
pub use user::{ActiveModel as UserActiveModel, Column as UserColumn, Entity as UserEntity};
pub type Role = role::Model;
pub use role::{ActiveModel as RoleActiveModel, Column as RoleColumn, Entity as RoleEntity};
pub type UserRole = user_role::Model;
pub use user_role::{
    ActiveModel as UserRoleActiveModel, Column as UserRoleColumn, Entity as UserRoleEntity,
};