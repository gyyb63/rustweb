//! JWT 工具模块：提供 Token 签发与解析验证功能
//!
//! 使用 jsonwebtoken 库，算法 HS256（对称加密）。
//! - access token: 用于接口认证与权限校验（中间件读取 Claims）
//! - refresh token: 仅用于换取新的令牌对

use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

use crate::config::get_config;

/// JWT 载荷结构体（Claims）
///
/// 包含 JWT 标准字段（sub/exp/iat）与业务扩展字段（username/roles/permissions/typ）。
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    /// subject: 用户 id（与 sys_user.id 一致，MySQL int → i32）
    pub sub: i32,
    /// 业务字段：用户名，便于日志/审计不再二次查库
    pub username: String,
    /// 业务字段：用户角色编码列表（如 ["admin"]）
    pub roles: Vec<String>,
    /// 业务字段：用户权限编码列表（admin 角色为 ["*"]，表示全量权限）
    pub permissions: Vec<String>,
    /// expiration: 过期时间戳（秒级 Unix 时间），RFC 7519 标准字段
    pub exp: u64,
    /// issued at: 签发时间戳（秒级），RFC 7519 标准字段
    pub iat: u64,
    /// token 类型："access" | "refresh"，用于区分访问/刷新令牌
    pub typ: String,
    /// 会话 ID（UUID v4，对应 sys_user_session.session_id）
    ///
    /// 登录互斥的核心：同一账号的新登录会覆盖服务端会话记录，
    /// 旧令牌虽未过期，但 sid 与服务端不一致，中间件与刷新接口均拒绝。
    pub sid: String,
}

/// Token 类型枚举
#[derive(Clone, Copy, Debug)]
pub enum TokenType {
    /// 访问令牌（短期，用于接口认证与权限校验）
    Access,
    /// 刷新令牌（长期，仅用于换取新的令牌对）
    Refresh,
}

impl TokenType {
    /// 返回令牌类型对应的 claims.typ 字符串值
    fn as_str(&self) -> &'static str {
        match self {
            TokenType::Access => "access",
            TokenType::Refresh => "refresh",
        }
    }

    /// 返回该类型令牌的过期时间
    /// - 返回: 有效期（分钟），取值来自全局 JWT 配置
    fn expire_minutes(&self) -> i64 {
        let config = get_config().get_jwt_config();
        match self {
            TokenType::Access => config.get_expire_minutes(),
            TokenType::Refresh => config.get_refresh_expire_minutes(),
        }
    }
}

/// 签发令牌所需的输入参数
pub struct TokenInput {
    /// 用户 id
    pub user_id: i32,
    /// 用户名
    pub username: String,
    /// 角色编码列表；refresh 令牌建议传空 Vec（最小暴露）
    pub roles: Vec<String>,
    /// 权限编码列表；refresh 令牌建议传空 Vec
    pub permissions: Vec<String>,
    /// 会话 ID（登录时生成，access 与 refresh 令牌共用）
    pub session_id: String,
}

/// 签发 JWT Token
/// - input: 载荷数据（用户标识、角色、权限）
/// - typ: 令牌类型（access/refresh），决定过期时间与 typ 声明
/// - 返回: 签名后的 JWT 字符串 (header.payload.signature)；错误见 jsonwebtoken::errors::Error
///
/// 说明: 签名算法硬编码 HS256（与 config.yml.bak `jwt.algorithm` 一致）；
///       `jwt.algorithm` 配置项预留动态算法扩展，本轮不实现解析。
pub fn encode_token(
    input: &TokenInput,
    typ: TokenType,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = chrono::Utc::now();
    let config = get_config().get_jwt_config();

    let claims = Claims {
        sub: input.user_id,
        username: input.username.clone(),
        roles: input.roles.clone(),
        permissions: input.permissions.clone(),
        exp: (now + chrono::Duration::minutes(typ.expire_minutes())).timestamp() as u64,
        iat: now.timestamp() as u64,
        typ: typ.as_str().to_string(),
        sid: input.session_id.clone(),
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.get_secret().as_bytes()),
    )
}

/// 解析并验证 JWT Token
/// - token: 完整的 JWT 字符串
/// - secret: 与签发时相同的对称密钥字节切片
/// - 返回: 验签通过且未过期的 Claims；错误见 jsonwebtoken::errors::Error
///   （其中 ErrorKind::ExpiredSignature 表示令牌已过期，可与"无效令牌"区分）
pub fn decode_token(token: &str, secret: &[u8]) -> Result<Claims, jsonwebtoken::errors::Error> {
    // 以指定算法创建验证策略（默认要求 exp 存在且未过期）
    let mut validation = Validation::new(Algorithm::HS256);
    // 载荷中不携带 aud，关闭受众校验避免误判
    validation.validate_aud = false;
    // jsonwebtoken 默认 leeway 为 60 秒（过期 60 秒内仍放行），
    // 置 0 使过期判定即时生效，保证中间件对过期令牌立刻返回 401
    validation.leeway = 0;
    decode::<Claims>(token, &DecodingKey::from_secret(secret), &validation).map(|d| d.claims)
}

/// 解析令牌但不校验过期时间（登出场景使用）
/// - token: 完整的 JWT 字符串
/// - secret: 签名密钥
/// - 返回: 载荷；签名错误或格式非法时返回错误
///
/// 说明: 用户可能在令牌过期后才点登出，此时仍需读出 sub/sid，
///       以便清理服务端会话记录；仅关闭过期校验，签名校验照常执行。
pub fn decode_token_allow_expired(token: &str, secret: &[u8]) -> Result<Claims, jsonwebtoken::errors::Error> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_aud = false;
    validation.leeway = 0;
    validation.validate_exp = false;
    decode::<Claims>(token, &DecodingKey::from_secret(secret), &validation).map(|d| d.claims)
}