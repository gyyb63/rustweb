//! 数据访问层（Repository）：封装 sys_user / sys_role / sys_user_role 的查询
//!
//! 依赖 Sea-ORM 实体（crate::modules::auth::entity）与共享的 `DatabaseConnection`。
//! 约定: 本层只负责数据存取并将 Sea-ORM 的 `DbErr` 原样返回，
//!       错误到业务语义（ApiError）的映射由 service 层统一处理。

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QuerySelect};

use crate::modules::auth::entity::{sys_role, sys_user, sys_user_role};

/// 用户相关的数据访问仓库
pub struct UserRepository;

impl UserRepository {
    /// 根据用户名查询用户
    /// - db: 数据库连接
    /// - username: 用户名
    /// - 返回: 查询结果；`None` 表示用户不存在（账号状态判断由 service 层负责）
    pub async fn find_by_username(
        db: &DatabaseConnection,
        username: &str,
    ) -> Result<Option<sys_user::Model>, DbErr> {
        sys_user::Entity::find()
            .filter(sys_user::Column::Username.eq(username))
            .one(db)
            .await
    }

    /// 根据主键查询用户
    /// - db: 数据库连接
    /// - id: 用户主键
    /// - 返回: 查询结果；`None` 表示用户不存在
    pub async fn find_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<sys_user::Model>, DbErr> {
        sys_user::Entity::find_by_id(id).one(db).await
    }

    /// 查询用户状态（认证中间件逐请求校验使用）
    /// - db: 数据库连接
    /// - id: 用户主键
    /// - 返回: 外层 `None` 表示用户不存在；内层 `None` 表示 status 为 NULL
    ///
    /// 只查询 status 一列，避免每个请求都把密码哈希等大字段取回来。
    pub async fn find_status_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<Option<i32>>, DbErr> {
        let row: Option<(Option<i32>,)> = sys_user::Entity::find_by_id(id)
            .select_only()
            .column(sys_user::Column::Status)
            .into_tuple()
            .one(db)
            .await?;
        Ok(row.map(|(status,)| status))
    }

    /// 查询用户的角色编码与权限编码
    /// - db: 数据库连接
    /// - user_id: 用户主键
    /// - 返回: `(角色编码列表, 去重后的权限编码列表)`
    ///
    /// 实现为两段查询:
    /// 1. 按 userId 查 sys_user_role 得到 role_id 列表
    /// 2. 按 Id.is_in 查 sys_role，并将 permissions（逗号分隔）展开去重
    pub async fn find_roles_by_user_id(
        db: &DatabaseConnection,
        user_id: i32,
    ) -> Result<(Vec<String>, Vec<String>), DbErr> {
        // 1) 查询用户与角色的关联记录，收集 role_id
        let role_links: Vec<sys_user_role::Model> = sys_user_role::Entity::find()
            .filter(sys_user_role::Column::UserId.eq(user_id))
            .all(db)
            .await?;
        let role_ids: Vec<i32> = role_links.iter().map(|link| link.role_id).collect();

        // 无任何角色时直接返回空列表
        if role_ids.is_empty() {
            return Ok((Vec::new(), Vec::new()));
        }

        // 2) 查询角色记录，收集角色编码并按逗号展开、去重权限编码
        let roles: Vec<sys_role::Model> = sys_role::Entity::find()
            .filter(sys_role::Column::Id.is_in(role_ids))
            .all(db)
            .await?;

        let role_codes: Vec<String> = roles.iter().map(|r| r.role_code.clone()).collect();

        let mut permissions: Vec<String> = Vec::new();
        for role in &roles {
            for code in role.permissions.split(',') {
                let code = code.trim();
                if !code.is_empty() && !permissions.iter().any(|p| p == code) {
                    permissions.push(code.to_string());
                }
            }
        }

        Ok((role_codes, permissions))
    }
}