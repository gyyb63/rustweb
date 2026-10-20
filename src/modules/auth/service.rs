//! 认证业务逻辑层（Service）
//!
//! 处理登录认证（bcrypt 密码校验）、令牌签发/刷新与登出等核心业务用例。
//! 约定: 本层负责业务语义，数据库错误统一映射为 ApiError（见 shared::error）。

use std::collections::HashMap;

use sea_orm::DatabaseConnection;

use crate::shared::ApiError;
use crate::modules::auth::model::{AuthResponse, LoginRequest, LoginResponse, RefreshRequest, UserResponse};
use crate::modules::auth::repository::UserRepository;
use crate::config::get_config;
use crate::shared::{jwt, jwt::TokenType, TokenBlacklist};

/// 登录业务用例
/// - db: 数据库连接
/// - data: 登录请求（用户名 + 密码）
/// - 返回: 成功时返回令牌对与用户信息（含角色）；失败返回 ApiError
///   - 404 用户不存在 / 403 账号已禁用 / 401 用户名或密码错误
///
/// 流程: 查用户 → 状态校验 → bcrypt 密码校验（spawn_blocking）→
///       联表查询角色权限 → 签发 access/refresh 令牌对。
pub async fn login_service(
    db: &DatabaseConnection,
    data: LoginRequest,
) -> Result<LoginResponse, ApiError> {
    // 1) 查询用户（status 判断与密码校验在本层完成）
    let user = UserRepository::find_by_username(db, &data.username)
        .await
        .map_err(|e| {
            tracing::error!(username = %data.username, "按用户名查询用户失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?
        .ok_or_else(|| ApiError::NotFound("用户不存在".to_string()))?;

    // 2) 账号状态校验: 1=正常，其他（含 NULL，脏数据按最安全策略处理）=禁用
    if user.status.unwrap_or(0) != 1 {
        return Err(ApiError::Forbidden("账号已禁用".to_string()));
    }

    // 3) 密码校验: 密码哈希缺失（NULL/空串）视为无有效凭据，直接拒绝；
    //    bcrypt 校验（cost=12 约 100~250ms 纯 CPU，放入阻塞线程池避免卡住 tokio worker）
    let Some(password_hash) = user.password_hash.as_deref().filter(|h| !h.is_empty()) else {
        return Err(ApiError::Unauthorized("用户名或密码错误".to_string()));
    };
    let password = data.password.clone();
    let password_hash = password_hash.to_string();
    let password_matched = tokio::task::spawn_blocking(move || bcrypt::verify(&password, &password_hash))
        .await
        .map_err(|e| {
            tracing::error!("密码校验任务执行失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?
        .map_err(|e| {
            tracing::error!("密码哈希校验出错: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;
    if !password_matched {
        return Err(ApiError::Unauthorized("用户名或密码错误".to_string()));
    }

    // 4) 联表查询角色与权限编码（登录时查询并写入令牌 Claims）
    let (roles, permissions) = UserRepository::find_roles_by_user_id(db, user.id).await?;

    // 5) 签发令牌对（refresh 令牌最小暴露，不携带角色权限）
    let access_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username.clone(),
        roles: roles.clone(),
        permissions: permissions.clone(),
    };
    let refresh_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username.clone(),
        roles: Vec::new(),
        permissions: Vec::new(),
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
///   - 401 令牌过期/无效/类型错误/已注销 / 403 账号已禁用
///
/// 流程: 解码校验（区分过期/无效）→ 类型校验（仅 refresh）→ 黑名单校验 →
///       用户状态校验 → 重查角色权限（签发时刻查库，保证权限变更即时生效）→ 重签令牌对。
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

    // 4) 校验用户仍存在且未被禁用（NULL 状态按最安全策略视为禁用）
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

    // 5) 重查角色权限（签发时刻允许查库，保证权限变更即时生效）
    let (roles, permissions) = UserRepository::find_roles_by_user_id(db, user.id).await?;

    // 6) 重签令牌对
    let access_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username.clone(),
        roles,
        permissions,
    };
    let refresh_input = jwt::TokenInput {
        user_id: user.id,
        username: user.username,
        roles: Vec::new(),
        permissions: Vec::new(),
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
/// - blacklist: 令牌黑名单
/// - data: 待注销的令牌（access 或 refresh 均可）
/// - 返回: 成功返回 ()；令牌为非法 JWT 格式时返回 400
///
/// 说明: 令牌必须为可解析的合法 JWT（允许已过期）才加入黑名单，
///       防止垃圾数据灌入内存集合；登出后该令牌在认证中间件/刷新接口中被拒绝。
pub async fn logout_service(blacklist: &TokenBlacklist, data: RefreshRequest) -> Result<(), ApiError> {
    let secret = get_config().get_jwt_config().get_secret().clone();
    match jwt::decode_token(&data.token, secret.as_bytes()) {
        Ok(_) => {}
        Err(e) => {
            use jsonwebtoken::errors::ErrorKind;
            // 已过期的合法令牌同样允许注销
            if e.kind() != &ErrorKind::ExpiredSignature {
                return Err(ApiError::BadRequest("非法的令牌格式".to_string()));
            }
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