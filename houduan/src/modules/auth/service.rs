//! 认证业务逻辑层（Service）
//!
//! 处理登录认证（bcrypt 密码校验）、令牌签发/刷新与登出等核心业务用例。
//! 约定: 本层负责业务语义，数据库错误统一映射为 ApiError（见 shared::error）。

use std::collections::HashMap;

use chrono::{Duration, Utc};
use once_cell::sync::Lazy;
use sea_orm::DatabaseConnection;
use uuid::Uuid;

use crate::modules::auth::model::{AuthResponse, LoginRequest, LoginResponse, RefreshRequest, UserResponse};
use crate::modules::auth::repository::UserRepository;
use crate::modules::auth::session::repository::SessionRepository;
use crate::config::get_config;
use crate::shared::{jwt, jwt::TokenType, validation, ApiError, LoginGuard, TokenBlacklist};

/// 占位密码哈希：用户不存在时也执行一次 bcrypt 校验，
/// 避免攻击者通过响应时间或错误文案枚举用户名。
///
/// 首次使用时在阻塞线程池中生成（cost=12，约 100~250ms），之后复用。
static DUMMY_PASSWORD_HASH: Lazy<String> = Lazy::new(|| {
    bcrypt::hash("rustxm-dummy-password-not-a-real-credential", 12)
        .expect("生成占位密码哈希失败")
});

/// 获取占位密码哈希
fn dummy_password_hash() -> String {
    DUMMY_PASSWORD_HASH.clone()
}

/// 登录业务用例
/// - db: 数据库连接
/// - guard: 登录失败频控（按用户名锁定）
/// - data: 登录请求（用户名 + 密码）
/// - login_ip: 登录 IP（由 handler 从请求头提取，可为 None）
/// - user_agent: 客户端标识（由 handler 从请求头提取，可为 None）
/// - 返回: 成功时返回令牌对与用户信息（含角色）；失败返回 ApiError
///   - 400 用户名/密码为空 / 401 用户名或密码错误 / 403 账号已禁用 / 429 失败次数超限
///
/// 流程: 入参校验 → 频控检查 → 查用户 → bcrypt 密码校验（spawn_blocking）→
///       状态校验 → 联表查询角色权限 → 生成会话 ID 并覆盖服务端会话 →
///       签发携带 sid 的 access/refresh 令牌对。
///
/// 安全要点：
/// 1. 用户不存在时仍执行一次占位 bcrypt 校验，并返回与密码错误完全一致的 401；
/// 2. 先校验密码、后校验账号状态，未掌握密码的人无法通过 403 枚举账号；
/// 3. 连续失败达到阈值后锁定账号一段时间，返回 429。
pub async fn login_service(
    db: &DatabaseConnection,
    guard: &LoginGuard,
    data: LoginRequest,
    login_ip: Option<String>,
    user_agent: Option<String>,
) -> Result<LoginResponse, ApiError> {
    // 0) 入参归一化与校验
    let username = data.username.trim().to_string();
    validation::require_text("用户名", &username, 255)?;
    if data.password.is_empty() {
        return Err(ApiError::BadRequest("密码不能为空".to_string()));
    }
    // 与 MySQL 大小写不敏感排序规则保持一致
    let guard_key = username.to_lowercase();

    // 1) 频控：锁定期内直接 429，不再查库、不再验密
    if let Some(retry_after) = guard.retry_after(&guard_key).await {
        return Err(ApiError::TooManyRequests(format!(
            "登录失败次数过多，请 {} 秒后重试",
            retry_after
        )));
    }

    // 2) 查询用户；不存在时继续执行占位密码校验，保证错误文案与耗时一致
    let user = UserRepository::find_by_username(db, &username)
        .await
        .map_err(|e| {
            tracing::error!(username = %username, "按用户名查询用户失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

    // 3) 密码校验: 密码哈希缺失（NULL/空串）视为无有效凭据，但仍执行占位校验；
    //    bcrypt 校验（cost=12 约 100~250ms 纯 CPU，放入阻塞线程池避免卡住 tokio worker）
    let stored_hash = user
        .as_ref()
        .and_then(|u| u.password_hash.as_deref())
        .filter(|h| !h.is_empty())
        .map(str::to_string);
    let has_stored_hash = stored_hash.is_some();
    let password = data.password;
    let password_matched = tokio::task::spawn_blocking(move || {
        let hash = stored_hash.unwrap_or_else(dummy_password_hash);
        bcrypt::verify(&password, &hash)
    })
    .await
    .map_err(|e| {
        tracing::error!("密码校验任务执行失败: {:?}", e);
        ApiError::Internal("服务器内部错误".to_string())
    })?
    .map_err(|e| {
        tracing::error!("密码哈希校验出错: {:?}", e);
        ApiError::Internal("服务器内部错误".to_string())
    })?;

    // 用户不存在或密码哈希缺失时，即使占位校验意外通过也视为失败
    if !password_matched || !has_stored_hash {
        if guard.record_failure(&guard_key).await {
            let retry_after = guard.retry_after(&guard_key).await.unwrap_or(1);
            return Err(ApiError::TooManyRequests(format!(
                "登录失败次数过多，请 {} 秒后重试",
                retry_after
            )));
        }
        return Err(ApiError::Unauthorized("用户名或密码错误".to_string()));
    }

    let user = user.expect("密码校验通过时用户必然存在");

    // 4) 密码正确后再判断状态: 1=正常，其他（含 NULL，脏数据按最安全策略处理）=禁用
    if user.status.unwrap_or(0) != 1 {
        guard.record_success(&guard_key).await;
        return Err(ApiError::Forbidden("账号已禁用".to_string()));
    }
    guard.record_success(&guard_key).await;

    // 5) 联表查询角色与权限编码（登录时查询并写入令牌 Claims）
    let (roles, permissions) = UserRepository::find_roles_by_user_id(db, user.id).await?;

    // 6) 生成会话 ID 并写入服务端会话表
    //    按 user_id 唯一键覆盖旧会话，新登录直接顶掉先登录的设备；
    //    会话有效期与 refresh 令牌保持一致，过期后旧令牌无法通过中间件校验。
    let session_id = Uuid::new_v4().to_string();
    let expire_time = Utc::now()
        + Duration::minutes(get_config().get_jwt_config().get_refresh_expire_minutes());
    SessionRepository::replace_session(
        db,
        user.id,
        &session_id,
        expire_time,
        login_ip,
        user_agent,
    )
    .await?;

    // 7) 签发令牌对（refresh 令牌最小暴露，不携带角色权限；两者共用同一 sid）
    let access_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username.clone(),
        roles: roles.clone(),
        permissions: permissions.clone(),
        session_id: session_id.clone(),
    };
    let refresh_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username.clone(),
        roles: Vec::new(),
        permissions: Vec::new(),
        session_id,
    };
    let access_token = jwt::encode_token(&access_input, TokenType::Access)
        .map_err(internal_token_error)?;
    let refresh_token = jwt::encode_token(&refresh_input, TokenType::Refresh)
        .map_err(internal_token_error)?;

    Ok(LoginResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: get_config().get_jwt_config().get_expire_minutes() * 60,
        user: UserResponse {
            id: user.id,
            username: user.username,
            email: user.email.unwrap_or_default(),
            roles,
        },
    })
}

/// 令牌刷新业务用例
/// - db: 数据库连接
/// - blacklist: 令牌黑名单（登出的 refresh 令牌不再可用）
/// - data: 刷新请求（refresh token）
/// - 返回: 成功时返回新的令牌对；失败返回 ApiError
///   - 401 令牌过期/无效/类型错误/已注销/会话冲突 / 403 账号已禁用
///
/// 流程: 解码校验（区分过期/无效）→ 类型校验（仅 refresh）→ 黑名单校验 →
///       会话互斥校验（sid 必须匹配服务端当前会话）→ 用户状态校验 →
///       重查角色权限（签发时刻查库，保证权限变更即时生效）→ 沿用原 sid 重签令牌对。
pub async fn refresh_service(
    db: &DatabaseConnection,
    blacklist: &TokenBlacklist,
    data: RefreshRequest,
) -> Result<AuthResponse, ApiError> {
    // 1) 解析并验证 refresh 令牌（过期与无效区分提示）
    let secret = get_config().get_jwt_config().get_secret().clone();
    let claims = match jwt::decode_token(&data.token, secret.as_bytes()) {
        Ok(c) => c,
        Err(e) => {
            use jsonwebtoken::errors::ErrorKind;
            let err = match e.kind() {
                ErrorKind::ExpiredSignature => ApiError::Unauthorized("刷新令牌已过期".to_string()),
                _ => ApiError::Unauthorized("无效的刷新令牌".to_string()),
            };
            return Err(err);
        }
    };

    // 2) 类型校验: 仅接受 refresh 令牌（防止用 access 令牌换发）
    if claims.typ != "refresh" {
        return Err(ApiError::Unauthorized("令牌类型错误".to_string()));
    }

    // 3) 黑名单校验: 登出后的令牌拒绝换发
    if blacklist.contains(&data.token).await {
        return Err(ApiError::Unauthorized("令牌已注销".to_string()));
    }

    // 4) 会话互斥校验: 被顶下线设备的 refresh 令牌不能再续命
    //    刷新不轮换 sid，避免正常刷新把自己挤掉。
    match SessionRepository::find_by_user_id(db, claims.sub).await? {
        Some(session) if session.session_id != claims.sid => {
            return Err(ApiError::SessionConflict(
                "账号已在其他设备登录，请重新登录".to_string(),
            ));
        }
        Some(session) if session.expire_time <= Utc::now() => {
            return Err(ApiError::Unauthorized("会话已过期，请重新登录".to_string()));
        }
        None => {
            return Err(ApiError::SessionConflict(
                "会话已失效，请重新登录".to_string(),
            ));
        }
        Some(_) => {}
    }

    // 5) 校验用户仍存在且未被禁用（NULL 状态按最安全策略视为禁用）
    let user = UserRepository::find_by_id(db, claims.sub)
        .await
        .map_err(|e| {
            tracing::error!(user_id = claims.sub, "按主键查询用户失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?
        .ok_or_else(|| ApiError::Unauthorized("用户不存在或已被删除".to_string()))?;
    if user.status.unwrap_or(0) != 1 {
        return Err(ApiError::Forbidden("账号已禁用".to_string()));
    }

    // 6) 重查角色权限（签发时刻允许查库，保证权限变更即时生效）
    let (roles, permissions) = UserRepository::find_roles_by_user_id(db, user.id).await?;

    // 7) 沿用原 sid 重签令牌对（不轮换会话，避免刷新把当前设备挤掉）
    let access_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username.clone(),
        roles,
        permissions,
        session_id: claims.sid.clone(),
    };
    let refresh_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username,
        roles: Vec::new(),
        permissions: Vec::new(),
        session_id: claims.sid,
    };
    let access_token = jwt::encode_token(&access_input, TokenType::Access)
        .map_err(internal_token_error)?;
    let refresh_token = jwt::encode_token(&refresh_input, TokenType::Refresh)
        .map_err(internal_token_error)?;

    Ok(AuthResponse {
        access_token,
        refresh_token,
        token_type: "Bearer".to_string(),
        expires_in: get_config().get_jwt_config().get_expire_minutes() * 60,
    })
}

/// 登出业务用例
/// - db: 数据库连接（用于清理服务端会话）
/// - blacklist: 令牌黑名单
/// - data: 待注销的令牌（access 或 refresh 均可）
/// - 返回: 成功返回 ()；令牌为非法 JWT 格式时返回 400
///
/// 说明: 令牌必须为可解析的合法 JWT（允许已过期）才加入黑名单，
///       防止垃圾数据灌入内存集合；若令牌 sid 与服务端当前会话一致则删除该会话行，
///       不一致时不删除（避免旧设备的登出请求误删后来设备的新会话）。
pub async fn logout_service(
    db: &DatabaseConnection,
    blacklist: &TokenBlacklist,
    data: RefreshRequest,
) -> Result<(), ApiError> {
    let secret = get_config().get_jwt_config().get_secret().clone();
    // 允许已过期的合法令牌解析，以便读取 sub/sid 清理会话
    let claims = jwt::decode_token_allow_expired(&data.token, secret.as_bytes())
        .map_err(|_| ApiError::BadRequest("非法的令牌格式".to_string()))?;

    // 仅清理与令牌 sid 匹配的当前会话，避免误删其他设备的会话
    if let Some(session) = SessionRepository::find_by_user_id(db, claims.sub).await? {
        if session.session_id == claims.sid {
            SessionRepository::delete_by_user_and_session(db, claims.sub, &claims.sid).await?;
        }
    }

    blacklist.add(data.token).await;
    Ok(())
}

/// 令牌签发/组装失败的统一错误映射
/// - e: jsonwebtoken 产生的错误
/// - 返回: 统一 500 内部错误（详情仅记录日志）
fn internal_token_error(e: jsonwebtoken::errors::Error) -> ApiError {
    tracing::error!("签发令牌失败: {:?}", e);
    ApiError::Internal("服务器内部错误".to_string())
}

/// 演示函数: 返回一组键值对（供演示使用）
/// - 返回: 包含示例信息的 HashMap
pub async fn chuli() -> HashMap<String, String> {
    let mut a = HashMap::new();
    a.insert(String::from("信息"), String::from("这是后端返回的信息"));
    a
}

/// 演示函数: 返回一组用户信息（供根路径演示端点使用）
/// - 返回: 演示用户列表
pub async fn kaishi() -> Vec<UserResponse> {
    let data = UserResponse {
        username: "123456".to_string(),
        email: "没有邮箱.".to_string(),
        id: 10,
        roles: vec![],
    };
    vec![data]
}