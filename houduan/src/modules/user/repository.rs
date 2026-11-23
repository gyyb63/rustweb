//! 用户管理数据访问层
//!
//! 用户主体复用 `auth` 模块定义的 `sys_user / sys_role / sys_user_role` 实体，
//! 与本模块新增的 `sys_store / sys_user_profile / sys_user_login_log` 实体组合查询。
//! 所有跨表关系均为逻辑外键（由应用层维护），不依赖数据库物理约束。

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sea_orm::{
    sea_query::Expr, ColumnTrait, Condition, ConnectionTrait, DatabaseConnection, DbErr,
    EntityTrait, ExprTrait, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect, QueryTrait,
};

use crate::modules::auth::entity::{sys_role, sys_user, sys_user_role};
use crate::modules::user::entity::{sys_store, sys_user_login_log, sys_user_profile};
use crate::modules::user::model::UserListQuery;

/// 用户管理数据访问仓库
pub struct UserManageRepository;

impl UserManageRepository {
    /// 分页查询用户主体（筛选在 SQL 层完成）
    /// - 返回: `(当前页用户列表, 满足条件的总条数)`
    pub async fn find_page(
        db: &DatabaseConnection,
        query: &UserListQuery,
    ) -> Result<(Vec<sys_user::Model>, u64), DbErr> {
        let mut filters = Condition::all();

        // 关键词：姓名 / 账号 / 手机号三列模糊匹配
        if let Some(kw) = query
            .keyword
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let pattern = format!("%{}%", kw);
            filters = filters.add(
                Condition::any()
                    .add(sys_user::Column::Name.like(&pattern))
                    .add(sys_user::Column::Username.like(&pattern))
                    .add(sys_user::Column::Phone.like(&pattern)),
            );
        }

        // 状态：1=启用，0=禁用
        if let Some(status) = query.status {
            filters = filters.add(sys_user::Column::Status.eq(status));
        }

        // 角色筛选：用子查询从关联表定位用户 ID
        if let Some(role_id) = query.role_id {
            let subquery = sys_user_role::Entity::find()
                .select_only()
                .column(sys_user_role::Column::UserId)
                .filter(sys_user_role::Column::RoleId.eq(role_id))
                .into_query();
            filters = filters.add(sys_user::Column::Id.in_subquery(subquery));
        }

        // 门店筛选：用子查询从扩展表定位用户 ID
        if let Some(store_id) = query.store_id {
            let subquery = sys_user_profile::Entity::find()
                .select_only()
                .column(sys_user_profile::Column::UserId)
                .filter(sys_user_profile::Column::StoreId.eq(store_id))
                .into_query();
            filters = filters.add(sys_user::Column::Id.in_subquery(subquery));
        }

        let total = sys_user::Entity::find()
            .filter(filters.clone())
            .count(db)
            .await?;
        let items = sys_user::Entity::find()
            .filter(filters)
            .order_by_asc(sys_user::Column::Id)
            .offset(query.offset())
            .limit(query.limit())
            .all(db)
            .await?;

        Ok((items, total))
    }

    /// 按 ID 查询用户主体
    pub async fn find_user_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<sys_user::Model>, DbErr> {
        sys_user::Entity::find_by_id(id).one(db).await
    }

    /// 按账号查询用户主体（校验账号唯一性用）
    pub async fn find_user_by_username(
        db: &DatabaseConnection,
        username: &str,
    ) -> Result<Option<sys_user::Model>, DbErr> {
        sys_user::Entity::find()
            .filter(sys_user::Column::Username.eq(username))
            .one(db)
            .await
    }

    /// 按邮箱查询用户（校验唯一性用）
    pub async fn find_user_by_email(
        db: &DatabaseConnection,
        email: &str,
    ) -> Result<Option<sys_user::Model>, DbErr> {
        sys_user::Entity::find()
            .filter(sys_user::Column::Email.eq(email))
            .one(db)
            .await
    }

    /// 按手机号查询用户（校验唯一性用）
    pub async fn find_user_by_phone(
        db: &DatabaseConnection,
        phone: &str,
    ) -> Result<Option<sys_user::Model>, DbErr> {
        sys_user::Entity::find()
            .filter(sys_user::Column::Phone.eq(phone))
            .one(db)
            .await
    }

    /// 按 ID 查询角色
    pub async fn find_role_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<sys_role::Model>, DbErr> {
        sys_role::Entity::find_by_id(id).one(db).await
    }

    /// 按 ID 查询门店
    pub async fn find_store_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<Option<sys_store::Model>, DbErr> {
        sys_store::Entity::find_by_id(id).one(db).await
    }

    /// 批量查询用户扩展信息，返回 `user_id -> profile`
    pub async fn find_profiles_by_user_ids(
        db: &DatabaseConnection,
        user_ids: &[i32],
    ) -> Result<HashMap<i32, sys_user_profile::Model>, DbErr> {
        if user_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let rows = sys_user_profile::Entity::find()
            .filter(sys_user_profile::Column::UserId.is_in(user_ids.to_vec()))
            .all(db)
            .await?;
        Ok(rows.into_iter().map(|m| (m.user_id, m)).collect())
    }

    /// 批量查询用户角色，返回 `user_id -> (role_id, role_code, role_name)`
    ///
    /// 当前为单角色模型；若数据中存在多角色，按 `role_id` 升序取第一个，保证列表单值展示。
    pub async fn find_roles_by_user_ids(
        db: &DatabaseConnection,
        user_ids: &[i32],
    ) -> Result<HashMap<i32, (i32, String, String)>, DbErr> {
        if user_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let links = sys_user_role::Entity::find()
            .filter(sys_user_role::Column::UserId.is_in(user_ids.to_vec()))
            .order_by_asc(sys_user_role::Column::RoleId)
            .all(db)
            .await?;
        if links.is_empty() {
            return Ok(HashMap::new());
        }

        let role_ids: Vec<i32> = links.iter().map(|l| l.role_id).collect();
        let roles = sys_role::Entity::find()
            .filter(sys_role::Column::Id.is_in(role_ids))
            .all(db)
            .await?;
        let role_map: HashMap<i32, sys_role::Model> = roles
            .into_iter()
            .map(|r| (r.id, r))
            .collect();

        let mut result = HashMap::new();
        for link in links {
            if let Some(role) = role_map.get(&link.role_id) {
                result.entry(link.user_id).or_insert_with(|| {
                    (
                        role.id,
                        role.role_code.clone(),
                        role.role_name.clone(),
                    )
                });
            }
        }
        Ok(result)
    }

    /// 批量查询用户最近一次成功登录时间，返回 `user_id -> login_time`
    pub async fn find_last_login_by_user_ids(
        db: &DatabaseConnection,
        user_ids: &[i32],
    ) -> Result<HashMap<i32, DateTime<Utc>>, DbErr> {
        if user_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let rows: Vec<(i32, Option<DateTime<Utc>>)> = sys_user_login_log::Entity::find()
            .filter(sys_user_login_log::Column::UserId.is_in(user_ids.to_vec()))
            .filter(sys_user_login_log::Column::Success.eq(1))
            .select_only()
            .column(sys_user_login_log::Column::UserId)
            .column_as(
                Expr::col(sys_user_login_log::Column::LoginTime).max(),
                "last_login",
            )
            .group_by(sys_user_login_log::Column::UserId)
            .into_tuple()
            .all(db)
            .await?;

        Ok(rows
            .into_iter()
            .filter_map(|(user_id, time)| time.map(|t| (user_id, t)))
            .collect())
    }

    /// 查询用户角色关联记录（编辑时替换角色用）
    ///
    /// 泛型参数使其既能接收连接池也能接收事务句柄。
    pub async fn find_role_links_by_user_id<C: ConnectionTrait>(
        conn: &C,
        user_id: i32,
    ) -> Result<Vec<sys_user_role::Model>, DbErr> {
        sys_user_role::Entity::find()
            .filter(sys_user_role::Column::UserId.eq(user_id))
            .all(conn)
            .await
    }

    /// 查询用户扩展信息（编辑时定位记录用）
    pub async fn find_profile_by_user_id<C: ConnectionTrait>(
        conn: &C,
        user_id: i32,
    ) -> Result<Option<sys_user_profile::Model>, DbErr> {
        sys_user_profile::Entity::find()
            .filter(sys_user_profile::Column::UserId.eq(user_id))
            .one(conn)
            .await
    }

    /// 查询全部启用门店（下拉选项）
    pub async fn find_stores(db: &DatabaseConnection) -> Result<Vec<sys_store::Model>, DbErr> {
        sys_store::Entity::find()
            .filter(sys_store::Column::Status.eq(0))
            .order_by_asc(sys_store::Column::Id)
            .all(db)
            .await
    }

    /// 按 ID 批量查询门店（名称映射用，包含已停用门店，避免历史分配显示为空）
    pub async fn find_stores_by_ids(
        db: &DatabaseConnection,
        ids: &[i32],
    ) -> Result<Vec<sys_store::Model>, DbErr> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        sys_store::Entity::find()
            .filter(sys_store::Column::Id.is_in(ids.to_vec()))
            .all(db)
            .await
    }

    /// 查询全部角色（下拉选项）
    pub async fn find_roles(db: &DatabaseConnection) -> Result<Vec<sys_role::Model>, DbErr> {
        sys_role::Entity::find()
            .order_by_asc(sys_role::Column::Id)
            .all(db)
            .await
    }

    /// 判断用户是否拥有指定角色编码（多角色数据下也能正确判断）
    pub async fn user_has_role_code(
        db: &DatabaseConnection,
        user_id: i32,
        role_code: &str,
    ) -> Result<bool, DbErr> {
        let role = sys_role::Entity::find()
            .filter(sys_role::Column::RoleCode.eq(role_code))
            .one(db)
            .await?;
        let Some(role) = role else {
            return Ok(false);
        };
        let count = sys_user_role::Entity::find()
            .filter(sys_user_role::Column::UserId.eq(user_id))
            .filter(sys_user_role::Column::RoleId.eq(role.id))
            .count(db)
            .await?;
        Ok(count > 0)
    }

    /// 统计拥有指定角色编码且状态为启用的用户数
    ///
    /// 用于保护“系统至少保留一个启用的管理员”这条业务规则。
    pub async fn count_enabled_users_by_role_code(
        db: &DatabaseConnection,
        role_code: &str,
    ) -> Result<u64, DbErr> {
        let role = sys_role::Entity::find()
            .filter(sys_role::Column::RoleCode.eq(role_code))
            .one(db)
            .await?;
        let Some(role) = role else {
            return Ok(0);
        };
        let subquery = sys_user_role::Entity::find()
            .select_only()
            .column(sys_user_role::Column::UserId)
            .filter(sys_user_role::Column::RoleId.eq(role.id))
            .into_query();
        sys_user::Entity::find()
            .filter(sys_user::Column::Id.in_subquery(subquery))
            .filter(sys_user::Column::Status.eq(1))
            .count(db)
            .await
    }

    /// 删除指定时间之前的登录日志，返回删除条数
    ///
    /// 用于日志保留策略；调用方应做失败兜底，不能影响登录主流程。
    pub async fn delete_login_logs_before(
        db: &DatabaseConnection,
        cutoff: DateTime<Utc>,
    ) -> Result<u64, DbErr> {
        let result = sys_user_login_log::Entity::delete_many()
            .filter(sys_user_login_log::Column::LoginTime.lt(cutoff))
            .exec(db)
            .await?;
        Ok(result.rows_affected)
    }

    /// 按账号查询用户 ID（登录日志写入用；不存在时返回 0）
    pub async fn find_user_id_by_username(
        db: &DatabaseConnection,
        username: &str,
    ) -> Result<i32, DbErr> {
        let row: Option<(i32,)> = sys_user::Entity::find()
            .select_only()
            .column(sys_user::Column::Id)
            .filter(sys_user::Column::Username.eq(username))
            .into_tuple()
            .one(db)
            .await?;
        Ok(row.map(|(id,)| id).unwrap_or(0))
    }
}
