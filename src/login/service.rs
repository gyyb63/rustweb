use once_cell::sync::Lazy;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, DbErr, EntityTrait, PaginatorTrait,
    QueryFilter, QueryOrder, Set, TransactionTrait,
};
use serde_json::{json, Value};
use std::collections::HashSet;
use tracing::{info, warn};

use crate::error::ApiError;
use crate::utils::{auth, hashpass, ratelimit::{LoginRateLimiter, LOGIN_LIMITER}, sanitize::clean_text};

use super::models::{
    user_role::{ActiveModel as UserRoleActiveModel, Column as UserRoleColumn, Entity as UserRoleEntity},
    role::{ActiveModel as RoleActiveModel, Column as RoleColumn, Entity as RoleEntity, Model as Role},
    user::{ActiveModel as UserActiveModel, Column as UserColumn, Entity as UserEntity, Model as User},
};
use super::permission_cache::{RoleView, PERMISSION_CACHE};
use super::permissions::{ADMIN_ROLE_CODE, PERMISSIONS, SENSITIVE_PERMISSIONS, validate_permissions};

/// 用户不存在时也执行一次 bcrypt 校验，使"用户不存在"与"密码错误"两条路径耗时一致。
static DUMMY_HASH: Lazy<String> = Lazy::new(|| {
    hashpass::hashpass("pythonxm-dummy-password-for-timing-equalization").unwrap_or_default()
});

fn db_err(e: DbErr) -> ApiError {
    ApiError::internal(format!("数据库错误: {e}"))
}

fn user_json(u: &User) -> Value {
    json!({
        "id": u.id,
        "username": u.username,
        "name": u.name,
        "email": u.email,
        "phone": u.phone,
        "status": u.status,
    })
}

fn role_view(r: &Role) -> RoleView {
    RoleView {
        id: r.id,
        role_code: r.role_code.clone(),
        role_name: r.role_name.clone(),
        description: r.description.clone(),
        permissions: r
            .permissions
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .collect(),
    }
}

fn role_view_json(r: &Role) -> Value {
    role_view(r).to_json()
}

fn now() -> sea_orm::prelude::DateTime {
    chrono::Utc::now().naive_utc()
}

// ---------------- 认证 ----------------

pub async fn login(
    db: &DatabaseConnection,
    username: &str,
    password: &str,
    ip: &str,
) -> Result<Value, ApiError> {
    let username = clean_text(username, Some(50));
    let key = LoginRateLimiter::make_key(&username, ip);
    let (locked, remain) = LOGIN_LIMITER.is_locked(&key);
    if locked {
        warn!("登录被锁定拦截 user={} ip={} 剩余={}s", username, ip, remain);
        return Err(ApiError::too_many(format!("登录失败次数过多，请 {remain} 秒后再试")));
    }

    let user_opt = UserEntity::find()
        .filter(UserColumn::Username.eq(&username))
        .one(db)
        .await
        .map_err(db_err)?;

    let Some(user) = user_opt else {
        let _ = hashpass::checkpass(password, &DUMMY_HASH);
        LOGIN_LIMITER.record_failure(&key);
        warn!("登录失败(用户不存在) user={} ip={}", username, ip);
        return Err(ApiError::unauthorized("用户名或密码错误"));
    };

    if !hashpass::checkpass(password, &user.password) {
        LOGIN_LIMITER.record_failure(&key);
        warn!("登录失败(密码错误) user={} ip={}", username, ip);
        return Err(ApiError::unauthorized("用户名或密码错误"));
    }

    if user.status != 1 {
        LOGIN_LIMITER.record_failure(&key);
        warn!("登录失败(账号禁用) user={} ip={}", username, ip);
        return Err(ApiError::forbidden("账号已被禁用，请联系管理员"));
    }

    LOGIN_LIMITER.record_success(&key);
    info!("登录成功 user_id={} user={} ip={}", user.id, username, ip);
    issue_auth_package(db, &user).await
}

pub async fn register(
    db: &DatabaseConnection,
    username: &str,
    password: &str,
    name: &str,
    email: Option<&str>,
    phone: Option<&str>,
    ip: &str,
) -> Result<Value, ApiError> {
    let username = clean_text(username, Some(50));
    let name = clean_text(name, Some(50));
    let email = email.map(|s| clean_text(s, Some(255))).filter(|s| !s.is_empty());
    let phone = phone.map(|s| clean_text(s, Some(20))).filter(|s| !s.is_empty());

    let mut cond = Condition::any().add(UserColumn::Username.eq(&username));
    if let Some(e) = &email {
        cond = cond.add(UserColumn::Email.eq(e));
    }
    if let Some(p) = &phone {
        cond = cond.add(UserColumn::Phone.eq(p));
    }
    let existed = UserEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if let Some(e) = existed {
        if e.username == username {
            return Err(ApiError::conflict("用户名已存在"));
        }
        if e.email.is_some() && e.email == email {
            return Err(ApiError::conflict("邮箱已被注册"));
        }
        return Err(ApiError::conflict("手机号已被注册"));
    }

    let pwd = hashpass::hashpass(password)?;
    let ts = now();
    let am = UserActiveModel {
        username: Set(username),
        password: Set(pwd),
        email: Set(email),
        phone: Set(phone),
        status: Set(1),
        name: Set(name),
        create_time: Set(ts),
        update_time: Set(ts),
        ..Default::default()
    };
    let user = am.insert(db).await.map_err(db_err)?;
    info!("注册成功 user_id={} user={} ip={}", user.id, user.username, ip);
    issue_auth_package(db, &user).await
}

/// 登录/注册共用响应装配：token + 用户信息 + 角色 + 权限编码。
pub async fn issue_auth_package(db: &DatabaseConnection, user: &User) -> Result<Value, ApiError> {
    let token = auth::create_token(user.id, &user.username)
        .map_err(|e| ApiError::internal(format!("JWT 签发失败: {e}")))?;
    let (roles, granted) = get_user_permission_ctx(db, user.id).await?;
    let perms = permission_list(&granted);
    let roles_json: Vec<Value> = roles.iter().map(|r| r.to_json()).collect();
    Ok(json!({
        "token": token,
        "user": user_json(user),
        "roles": roles_json,
        "permissions": perms,
    }))
}

fn permission_list(granted: &Option<HashSet<String>>) -> Vec<String> {
    match granted {
        None => PERMISSIONS.iter().map(|(c, _)| c.to_string()).collect(),
        Some(set) => {
            let mut v: Vec<String> = set.iter().cloned().collect();
            v.sort();
            v
        }
    }
}

// ---------------- 当前用户 ----------------

async fn get_user(db: &DatabaseConnection, user_id: i32) -> Result<User, ApiError> {
    UserEntity::find_by_id(user_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("用户不存在"))
}

pub async fn user_me(db: &DatabaseConnection, user_id: i32) -> Result<Value, ApiError> {
    let user = get_user(db, user_id).await?;
    let (roles, granted) = get_user_permission_ctx(db, user_id).await?;
    let roles_json: Vec<Value> = roles.iter().map(|r| r.to_json()).collect();
    Ok(json!({
        "user": user_json(&user),
        "roles": roles_json,
        "permissions": permission_list(&granted),
    }))
}

pub async fn user_permissions(db: &DatabaseConnection, user_id: i32) -> Result<Value, ApiError> {
    let (roles, granted) = get_user_permission_ctx(db, user_id).await?;
    let roles_json: Vec<Value> = roles.iter().map(|r| r.to_json()).collect();
    Ok(json!({
        "roles": roles_json,
        "permissions": permission_list(&granted),
    }))
}

async fn fetch_roles(db: &DatabaseConnection, user_id: i32) -> Result<Vec<RoleView>, ApiError> {
    let links = UserRoleEntity::find()
        .filter(UserRoleColumn::UserId.eq(user_id))
        .all(db)
        .await
        .map_err(db_err)?;
    if links.is_empty() {
        return Ok(vec![]);
    }
    let ids: Vec<i32> = links.iter().map(|l| l.role_id).collect();
    let roles = RoleEntity::find()
        .filter(RoleColumn::Id.is_in(ids))
        .all(db)
        .await
        .map_err(db_err)?;
    Ok(roles.iter().map(role_view).collect())
}

fn compute_granted(roles: &[RoleView]) -> Option<HashSet<String>> {
    if roles.iter().any(|r| r.role_code == ADMIN_ROLE_CODE) {
        return None;
    }
    let mut granted = HashSet::new();
    for r in roles {
        granted.extend(r.permissions.iter().cloned());
    }
    Some(granted)
}

/// 权限上下文（角色列表 + 权限集合）：优先命中权限缓存，未命中走查询并回填；
/// granted 为 None 表示超级管理员（全量权限，与空集合严格区分）。
pub async fn get_user_permission_ctx(
    db: &DatabaseConnection,
    user_id: i32,
) -> Result<(Vec<RoleView>, Option<HashSet<String>>), ApiError> {
    if let Some(cached) = PERMISSION_CACHE.get(user_id) {
        return Ok(cached);
    }
    let roles = fetch_roles(db, user_id).await?;
    let granted = compute_granted(&roles);
    PERMISSION_CACHE.set(user_id, roles.clone(), granted.clone());
    Ok((roles, granted))
}

pub async fn get_user_roles(db: &DatabaseConnection, user_id: i32) -> Result<Vec<Value>, ApiError> {
    let (roles, _) = get_user_permission_ctx(db, user_id).await?;
    Ok(roles.iter().map(|r| r.to_json()).collect())
}

// ---------------- 角色管理 ----------------

pub async fn list_roles(db: &DatabaseConnection) -> Result<Vec<Value>, ApiError> {
    let roles = RoleEntity::find()
        .order_by_asc(RoleColumn::Id)
        .all(db)
        .await
        .map_err(db_err)?;
    Ok(roles.iter().map(role_view_json).collect())
}

pub async fn create_role(
    db: &DatabaseConnection,
    role_code: &str,
    role_name: &str,
    description: Option<&str>,
    permissions: Vec<String>,
    operator_id: i32,
) -> Result<Value, ApiError> {
    let role_code = clean_text(role_code, Some(50));
    let existed = RoleEntity::find()
        .filter(RoleColumn::RoleCode.eq(&role_code))
        .one(db)
        .await
        .map_err(db_err)?;
    if existed.is_some() {
        return Err(ApiError::conflict("角色编码已存在"));
    }
    let perms = validate_permissions(&permissions).map_err(ApiError::bad_request)?;
    let role_name = clean_text(role_name, Some(50));
    let description = description.map(|s| clean_text(s, Some(200)));
    let ts = now();
    let am = RoleActiveModel {
        role_code: Set(role_code.clone()),
        role_name: Set(role_name),
        description: Set(description),
        permissions: Set(perms.join(",")),
        create_time: Set(ts),
        update_time: Set(ts),
        ..Default::default()
    };
    let role = am.insert(db).await.map_err(db_err)?;
    info!("创建角色 role_id={} roleCode={} permissions={:?} operator={}", role.id, role.role_code, perms, operator_id);
    if perms.iter().any(|p| SENSITIVE_PERMISSIONS.contains(&p.as_str())) {
        warn!("授予敏感权限 role_id={} perms={:?} operator={}", role.id, perms, operator_id);
    }
    Ok(role_view_json(&role))
}

pub async fn update_role(
    db: &DatabaseConnection,
    role_id: i32,
    role_name: Option<String>,
    description: Option<String>,
    permissions: Option<Vec<String>>,
    operator_id: i32,
) -> Result<Value, ApiError> {
    let role = RoleEntity::find_by_id(role_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("角色不存在"))?;

    let mut am: RoleActiveModel = role.clone().into();
    if let Some(name) = role_name {
        am.role_name = Set(clean_text(&name, Some(50)));
    }
    if let Some(desc) = description {
        am.description = Set(Some(clean_text(&desc, Some(200))));
    }
    if let Some(perms_list) = permissions {
        if role.role_code == ADMIN_ROLE_CODE {
            return Err(ApiError::conflict("admin 角色权限不可修改"));
        }
        let perms = validate_permissions(&perms_list).map_err(ApiError::bad_request)?;
        if perms.iter().any(|p| SENSITIVE_PERMISSIONS.contains(&p.as_str())) {
            warn!("角色权限变更涉及敏感权限 role_id={} perms={:?} operator={}", role_id, perms, operator_id);
        }
        am.permissions = Set(perms.join(","));
    }
    am.update_time = Set(now());
    let updated = am.update(db).await.map_err(db_err)?;
    PERMISSION_CACHE.invalidate_role(role_id);
    info!("更新角色 role_id={} operator={}", role_id, operator_id);
    Ok(role_view_json(&updated))
}

pub async fn delete_role(db: &DatabaseConnection, role_id: i32, operator_id: i32) -> Result<(), ApiError> {
    let role = RoleEntity::find_by_id(role_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("角色不存在"))?;
    if role.role_code == ADMIN_ROLE_CODE {
        return Err(ApiError::conflict("内置 admin 角色不可删除"));
    }
    let linked = UserRoleEntity::find()
        .filter(UserRoleColumn::RoleId.eq(role_id))
        .one(db)
        .await
        .map_err(db_err)?;
    if linked.is_some() {
        return Err(ApiError::conflict("角色已关联用户，禁止删除"));
    }
    RoleEntity::delete_by_id(role_id).exec(db).await.map_err(db_err)?;
    PERMISSION_CACHE.invalidate_role(role_id);
    info!("删除角色 role_id={} roleCode={} operator={}", role_id, role.role_code, operator_id);
    Ok(())
}

// ---------------- 用户角色分配 ----------------

pub async fn get_user_roles_view(db: &DatabaseConnection, user_id: i32) -> Result<Vec<Value>, ApiError> {
    get_user(db, user_id).await?;
    get_user_roles(db, user_id).await
}

pub async fn assign_user_roles(
    db: &DatabaseConnection,
    user_id: i32,
    role_ids: Vec<i32>,
    operator_id: i32,
) -> Result<Vec<Value>, ApiError> {
    get_user(db, user_id).await?;
    let mut ids: Vec<i32> = Vec::new();
    for rid in role_ids {
        if !ids.contains(&rid) {
            ids.push(rid);
        }
    }
    if !ids.is_empty() {
        let found = RoleEntity::find()
            .filter(RoleColumn::Id.is_in(ids.clone()))
            .count(db)
            .await
            .map_err(db_err)?;
        if found as usize != ids.len() {
            return Err(ApiError::conflict("存在不存在的角色"));
        }
    }

    let tx = db.begin().await.map_err(db_err)?;
    UserRoleEntity::delete_many()
        .filter(UserRoleColumn::UserId.eq(user_id))
        .exec(&tx)
        .await
        .map_err(db_err)?;
    for rid in &ids {
        let ts = now();
        let am = UserRoleActiveModel {
            user_id: Set(user_id),
            role_id: Set(*rid),
            create_time: Set(ts),
            update_time: Set(ts),
            ..Default::default()
        };
        am.insert(&tx).await.map_err(db_err)?;
    }
    tx.commit().await.map_err(db_err)?;

    PERMISSION_CACHE.invalidate_user(user_id);
    info!("分配用户角色 user_id={} role_ids={:?} operator={}", user_id, ids, operator_id);
    let roles = get_user_roles(db, user_id).await?;
    if roles.iter().any(|r| {
        r.get("permissions")
            .and_then(|p| p.as_array())
            .map(|arr| {
                arr.iter().any(|v| {
                    v.as_str()
                        .map(|s| SENSITIVE_PERMISSIONS.contains(&s))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }) {
        warn!("用户被授予敏感权限 user_id={} operator={}", user_id, operator_id);
    }
    Ok(roles)
}