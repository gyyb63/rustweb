//! 用户管理业务逻辑层
//!
//! 不改动现有 `sys_user / sys_role / sys_user_role` 三表结构；
//! 门店 / 最近登录数据通过本模块新增的三张扩展表补齐。

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use sea_orm::{
    ActiveModelTrait,
    ActiveValue::{NotSet, Set},
    DatabaseConnection, EntityTrait, TransactionTrait,
};

use crate::modules::auth::entity::{sys_user, sys_user_role};
use crate::modules::user::entity::{sys_user_login_log, sys_user_profile};
use crate::modules::user::model::{
    CreateUserRequest, LoginLogInput, ResetPasswordRequest, RoleOption, StoreOption,
    UpdateUserRequest, UserListItem, UserListQuery, UserStatusUpdateRequest,
};
use crate::modules::user::repository::UserManageRepository as Repo;
use crate::shared::{validation, ApiError, PageParams, PageResponse};

/// 用户管理业务服务
pub struct UserService;

impl UserService {
    /// 分页查询用户列表，一次性补齐角色 / 门店 / 最近登录
    pub async fn list(
        db: &DatabaseConnection,
        query: &UserListQuery,
    ) -> Result<PageResponse<UserListItem>, ApiError> {
        let (users, total) = Repo::find_page(db, query).await?;
        let list = Self::build_list(db, users).await?;
        Ok(PageResponse::new(
            list,
            total,
            PageParams {
                page: query.page,
                page_size: query.page_size,
            },
        ))
    }

    /// 查询单个用户详情
    pub async fn get_detail(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<UserListItem, ApiError> {
        let user = Repo::find_user_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;
        Self::build_list(db, vec![user])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| ApiError::Internal("组装用户详情失败".to_string()))
    }

    /// 门店下拉选项
    pub async fn store_options(
        db: &DatabaseConnection,
    ) -> Result<Vec<StoreOption>, ApiError> {
        let stores = Repo::find_stores(db).await?;
        Ok(stores
            .into_iter()
            .map(|s| StoreOption {
                id: s.id,
                store_code: s.store_code,
                store_name: s.store_name,
            })
            .collect())
    }

    /// 角色下拉选项
    pub async fn role_options(db: &DatabaseConnection) -> Result<Vec<RoleOption>, ApiError> {
        let roles = Repo::find_roles(db).await?;
        Ok(roles
            .into_iter()
            .map(|r| RoleOption {
                id: r.id,
                role_code: r.role_code,
                role_name: r.role_name,
            })
            .collect())
    }

    /// 新增用户：事务内写 `sys_user` + `sys_user_role` + `sys_user_profile`
    pub async fn create(
        db: &DatabaseConnection,
        data: CreateUserRequest,
    ) -> Result<UserListItem, ApiError> {
        // 1) 入参校验
        let username = data.username.trim().to_string();
        validation::require_text("账号", &username, 255)?;
        let password = data.password;
        validation::require_text("密码", &password, 255)?;
        let name = data.name.trim().to_string();
        validation::require_text("姓名", &name, 255)?;
        let email = validation::normalize_optional(data.email);
        let phone = validation::normalize_optional(data.phone);
        validation::optional_max_len("邮箱", email.as_deref(), 255)?;
        validation::optional_max_len("手机号", phone.as_deref(), 20)?;
        validation::require_positive_id("角色", data.role_id)?;

        // 2) 业务校验：账号 / 邮箱 / 手机号唯一，角色与门店存在
        if Repo::find_user_by_username(db, &username).await?.is_some() {
            return Err(ApiError::BadRequest("账号已存在".to_string()));
        }
        Self::check_unique(db, email.as_deref(), phone.as_deref(), None).await?;
        Repo::find_role_by_id(db, data.role_id)
            .await?
            .ok_or_else(|| ApiError::BadRequest("角色不存在".to_string()))?;
        if let Some(store_id) = data.store_id {
            validation::require_positive_id("门店", store_id)?;
            Repo::find_store_by_id(db, store_id)
                .await?
                .ok_or_else(|| ApiError::BadRequest("门店不存在".to_string()))?;
        }

        // 3) bcrypt 加盐哈希（cost=12，纯 CPU，放阻塞线程池）
        let password_hash = tokio::task::spawn_blocking(move || bcrypt::hash(&password, 12))
            .await
            .map_err(|e| {
                tracing::error!("密码哈希任务执行失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?
            .map_err(|e| {
                tracing::error!("密码哈希生成失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        // 4) 事务写入三张表
        let now = Utc::now();
        let txn = db.begin().await?;
        let user = sys_user::ActiveModel {
            id: NotSet,
            username: Set(username),
            password_hash: Set(Some(password_hash)),
            email: Set(email),
            phone: Set(phone),
            status: Set(Some(1)),
            name: Set(Some(name)),
            create_time: Set(now),
            update_time: Set(now),
        }
        .insert(&txn)
        .await?;

        sys_user_role::ActiveModel {
            id: NotSet,
            user_id: Set(user.id),
            role_id: Set(data.role_id),
            create_time: Set(now),
            update_time: Set(now),
        }
        .insert(&txn)
        .await?;

        sys_user_profile::ActiveModel {
            id: NotSet,
            user_id: Set(user.id),
            store_id: Set(data.store_id),
            avatar_url: Set(None),
            create_time: Set(now),
            update_time: Set(now),
        }
        .insert(&txn)
        .await?;

        txn.commit().await?;
        Self::get_detail(db, user.id).await
    }

    /// 更新用户：账号不可改；角色整体替换，门店更新扩展表
    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        data: UpdateUserRequest,
    ) -> Result<UserListItem, ApiError> {
        // 1) 存在性与入参校验
        Repo::find_user_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;
        let name = data.name.trim().to_string();
        validation::require_text("姓名", &name, 255)?;
        let email = validation::normalize_optional(data.email);
        let phone = validation::normalize_optional(data.phone);
        validation::optional_max_len("邮箱", email.as_deref(), 255)?;
        validation::optional_max_len("手机号", phone.as_deref(), 20)?;
        validation::require_positive_id("角色", data.role_id)?;

        // 2) 业务校验
        Self::check_unique(db, email.as_deref(), phone.as_deref(), Some(id)).await?;
        Repo::find_role_by_id(db, data.role_id)
            .await?
            .ok_or_else(|| ApiError::BadRequest("角色不存在".to_string()))?;
        if let Some(store_id) = data.store_id {
            validation::require_positive_id("门店", store_id)?;
            Repo::find_store_by_id(db, store_id)
                .await?
                .ok_or_else(|| ApiError::BadRequest("门店不存在".to_string()))?;
        }

        // 3) 事务内逐表更新（仅 Set 业务字段，避免误改其他列）
        let now = Utc::now();
        let txn = db.begin().await?;

        sys_user::ActiveModel {
            id: Set(id),
            name: Set(Some(name)),
            email: Set(email),
            phone: Set(phone),
            update_time: Set(now),
            ..Default::default()
        }
        .update(&txn)
        .await?;

        // 单角色模型：先清空旧关联，再写入新关联
        let old_links = Repo::find_role_links_by_user_id(&txn, id).await?;
        for link in old_links {
            sys_user_role::Entity::delete_by_id(link.id).exec(&txn).await?;
        }
        sys_user_role::ActiveModel {
            id: NotSet,
            user_id: Set(id),
            role_id: Set(data.role_id),
            create_time: Set(now),
            update_time: Set(now),
        }
        .insert(&txn)
        .await?;

        // 扩展表不存在则补建，存在则更新门店
        match Repo::find_profile_by_user_id(&txn, id).await? {
            Some(profile) => {
                sys_user_profile::ActiveModel {
                    id: Set(profile.id),
                    store_id: Set(data.store_id),
                    update_time: Set(now),
                    ..Default::default()
                }
                .update(&txn)
                .await?;
            }
            None => {
                sys_user_profile::ActiveModel {
                    id: NotSet,
                    user_id: Set(id),
                    store_id: Set(data.store_id),
                    avatar_url: Set(None),
                    create_time: Set(now),
                    update_time: Set(now),
                }
                .insert(&txn)
                .await?;
            }
        }

        txn.commit().await?;
        Self::get_detail(db, id).await
    }

    /// 重置密码
    pub async fn reset_password(
        db: &DatabaseConnection,
        id: i32,
        data: ResetPasswordRequest,
    ) -> Result<(), ApiError> {
        Repo::find_user_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;
        let password = data.password;
        validation::require_text("密码", &password, 255)?;

        let password_hash = tokio::task::spawn_blocking(move || bcrypt::hash(&password, 12))
            .await
            .map_err(|e| {
                tracing::error!("密码哈希任务执行失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?
            .map_err(|e| {
                tracing::error!("密码哈希生成失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        sys_user::ActiveModel {
            id: Set(id),
            password_hash: Set(Some(password_hash)),
            update_time: Set(Utc::now()),
            ..Default::default()
        }
        .update(db)
        .await?;
        Ok(())
    }

    /// 启用 / 停用用户；禁止停用当前登录账号
    pub async fn update_status(
        db: &DatabaseConnection,
        id: i32,
        current_user_id: i32,
        data: UserStatusUpdateRequest,
    ) -> Result<(), ApiError> {
        validation::require_enum("状态", data.status, &[0, 1])?;
        Repo::find_user_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;
        if data.status == 0 && id == current_user_id {
            return Err(ApiError::BadRequest("不能停用当前登录账号".to_string()));
        }

        sys_user::ActiveModel {
            id: Set(id),
            status: Set(Some(data.status)),
            update_time: Set(Utc::now()),
            ..Default::default()
        }
        .update(db)
        .await?;
        Ok(())
    }

    /// 记录一条登录日志（best-effort：失败只告警，不影响登录主流程）
    pub async fn record_login_log(db: &DatabaseConnection, input: LoginLogInput) {
        let username = input.username.trim().to_string();
        if username.is_empty() {
            return;
        }
        let user_id = match Repo::find_user_id_by_username(db, &username).await {
            Ok(id) => id,
            Err(e) => {
                tracing::warn!("查询登录用户 ID 失败，日志记为未知用户: {:?}", e);
                0
            }
        };
        let active = sys_user_login_log::ActiveModel {
            id: NotSet,
            user_id: Set(user_id),
            username: Set(username),
            login_time: Set(Utc::now()),
            ip: Set(input.ip),
            user_agent: Set(input.user_agent),
            success: Set(if input.success { 1 } else { 0 }),
            fail_reason: Set(input.fail_reason),
        };
        if let Err(e) = active.insert(db).await {
            tracing::warn!("写入登录日志失败: {:?}", e);
        }
    }

    /// 为一批用户并行补齐角色 / 门店 / 最近登录，组装成列表行
    async fn build_list(
        db: &DatabaseConnection,
        users: Vec<sys_user::Model>,
    ) -> Result<Vec<UserListItem>, ApiError> {
        if users.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<i32> = users.iter().map(|u| u.id).collect();
        let (roles, profiles, last_logins, stores) = tokio::try_join!(
            Repo::find_roles_by_user_ids(db, &ids),
            Repo::find_profiles_by_user_ids(db, &ids),
            Repo::find_last_login_by_user_ids(db, &ids),
            Repo::find_all_stores(db),
        )?;
        let store_names: HashMap<i32, String> = stores
            .into_iter()
            .map(|s| (s.id, s.store_name))
            .collect();

        Ok(users
            .into_iter()
            .map(|u| Self::build_item(u, &roles, &profiles, &store_names, &last_logins))
            .collect())
    }

    /// 组装单行；关联数据缺失时给出安全的默认值
    fn build_item(
        user: sys_user::Model,
        roles: &HashMap<i32, (i32, String, String)>,
        profiles: &HashMap<i32, sys_user_profile::Model>,
        store_names: &HashMap<i32, String>,
        last_logins: &HashMap<i32, DateTime<Utc>>,
    ) -> UserListItem {
        let (role_id, role_code, role_name) = roles
            .get(&user.id)
            .cloned()
            .unwrap_or((0, String::new(), "未分配角色".to_string()));
        let store_id = profiles.get(&user.id).and_then(|p| p.store_id);
        let store_name = store_id
            .and_then(|id| store_names.get(&id))
            .cloned()
            .unwrap_or_default();

        UserListItem {
            id: user.id,
            name: user.name.unwrap_or_default(),
            username: user.username,
            email: user.email.unwrap_or_default(),
            phone: user.phone.unwrap_or_default(),
            role_id,
            role_code,
            role_name,
            store_id,
            store_name,
            status: user.status.unwrap_or(0),
            last_login: last_logins.get(&user.id).copied(),
            create_time: user.create_time,
        }
    }

    /// 校验邮箱 / 手机号唯一性；`except_id` 为更新时排除的自身 ID
    async fn check_unique(
        db: &DatabaseConnection,
        email: Option<&str>,
        phone: Option<&str>,
        except_id: Option<i32>,
    ) -> Result<(), ApiError> {
        if let Some(email) = email {
            if let Some(found) = Repo::find_user_by_email(db, email).await? {
                if Some(found.id) != except_id {
                    return Err(ApiError::BadRequest("邮箱已被使用".to_string()));
                }
            }
        }
        if let Some(phone) = phone {
            if let Some(found) = Repo::find_user_by_phone(db, phone).await? {
                if Some(found.id) != except_id {
                    return Err(ApiError::BadRequest("手机号已被使用".to_string()));
                }
            }
        }
        Ok(())
    }
}
