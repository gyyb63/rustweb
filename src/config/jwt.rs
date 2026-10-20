use serde::{Deserialize, Serialize};

/// JWT 配置结构体
///
/// 与 `config.yml` 中 `jwt` 节一一对应：
/// ```yaml
/// jwt:
///   secret: "..."
///   algorithm: "HS256"
///   access_token_expire_minutes: 30      # access token 过期时间（分钟）
///   refresh_token_expire_minutes: 43200  # refresh token 过期时间（分钟，30 天）
/// ```
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct JwtConfig {
    /// JWT 签名密钥（HS256 对称密钥，生产环境务必更换）
    secret: String,
    /// 签名算法（当前仅支持 HS256，字段预留扩展）
    algorithm: String,
    /// access token 过期时间（分钟）
    access_token_expire_minutes: i64,
    /// refresh token 过期时间（分钟）
    refresh_token_expire_minutes: i64,
}

impl JwtConfig {
    /// 获取 access token 的过期时间
    /// - 返回: access token 有效期（分钟）
    pub fn get_expire_minutes(&self) -> i64 {
        self.access_token_expire_minutes
    }

    /// 获取 refresh token 的过期时间
    /// - 返回: refresh token 有效期（分钟）
    pub fn get_refresh_expire_minutes(&self) -> i64 {
        self.refresh_token_expire_minutes
    }

    /// 获取 JWT 签名密钥
    /// - 返回: 密钥字符串引用
    pub fn get_secret(&self) -> &String {
        &self.secret
    }
}