

//! JWT 工具模块：提供 Token 签发、解析、验证功能
//! 使用 jsonwebtoken 库，算法默认 HS256（对称加密）


use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
// encode/decode: 核心签发/解析函数
// Header: JWT 头部（算法、kid 等）
// Validation: 验证策略（过期、签发者、受众等）
// EncodingKey/DecodingKey: 密钥包装类型

use serde::{Serialize, Deserialize};

use crate::myconfig::get_config;
// Serde trait：让 Claims 可自动序列化/反序列化为 JSON

/// JWT 载荷结构体（Claims）
/// 包含标准字段 + 业务扩展字段
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    /// subject: 用户唯一标识（通常为 user_id 字符串）
    pub sub: i32,
    /// 业务字段：用户名，便于日志/审计不再二次查库
    pub username: String,
    /// expiration: 过期时间戳（秒级 Unix 时间），RFC 7519 标准字段
    pub exp: usize,
    /// issued at: 签发时间戳（秒级），RFC 7519 标准字段
    pub iat: usize,
    /// token 类型："access" | "refresh"，用于区分访问/刷新令牌
    pub typ: String,
}

/// 签发 JWT Token
/// - claims: 载荷数据（含 sub、exp、typ 等）
/// - secret: HS256 对称密钥字节切片（建议 >= 32 字节）
/// - 返回: 签名后的 JWT 字符串 (header.payload.signature)
pub fn encode_token(username:&str,id:i32) -> Result<String, jsonwebtoken::errors::Error> {
    // Header::default() -> HS256 算法、无 kid
    // EncodingKey::from_secret -> 将原始字节包装为 HMAC 密钥
    let now = chrono::Utc::now();
    let config=get_config().getjwtconfig();
    
    let claims = Claims {
        sub: id,                      // Claims.sub 是 String
        username: username.to_string(),
        exp: (now + chrono::Duration::minutes(config.get_expire_minutes())).timestamp() as usize,
        iat: now.timestamp() as usize,
        typ: "access".to_string(),              // 固定为 access
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(config.get_secret().as_bytes()))
}

/// 解析并验证 JWT Token
/// - token: 完整的 JWT 字符串
/// - secret: 与签发时相同的对称密钥
/// - 返回: 验签通过且未过期的 Claims 结构体
pub fn decode_token(token: &str, secret: &[u8]) -> Result<Claims, jsonwebtoken::errors::Error> {
    // 创建默认验证策略（HS256、不验证 iss/aud/nbf）
    let mut validation = Validation::default();
    // 显式开启过期时间校验（默认也是 true，此处强调意图）
    validation.validate_exp = true;
    // 解析: 验签 -> 检查 exp -> 反序列化 Claims
    // map(|d| d.claims) 丢弃 TokenData 包装，仅返回 Claims
    decode(token, &DecodingKey::from_secret(secret), &validation).map(|d| d.claims)
}

