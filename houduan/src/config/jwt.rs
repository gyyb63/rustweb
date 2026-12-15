use serde::{Deserialize, Serialize};

/// `config.yml.bak` 中预置的开发默认密钥，生产环境禁止使用
const DEFAULT_SECRET: &str = "herb-mgmt-super-secret-key-change-in-production-min-32-chars";

/// JWT 配置结构体
///
/// 与 `config.yml.bak` 中 `jwt` 节一一对应：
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

    /// 启动前校验 JWT 配置安全性
    /// - env: 当前运行环境（`APP_ENV`，默认 development）
    /// - 返回: 配置安全时返回 `Ok(())`，否则返回可读错误信息
    ///
    /// 规则：
    /// 1. 密钥不能为空，长度不少于 32 字节；
    /// 2. 算法当前只实现 HS256，配置成其他值会与代码行为不一致；
    /// 3. 生产环境禁止使用仓库内置的默认密钥（否则任何人都能伪造令牌）。
    pub fn validate(&self, env: &str) -> Result<(), String> {
        if self.secret.trim().is_empty() {
            return Err("jwt.secret 不能为空".to_string());
        }
        if self.secret.len() < 32 {
            return Err("jwt.secret 长度不能少于 32 字节".to_string());
        }
        if !self.algorithm.eq_ignore_ascii_case("HS256") {
            return Err(format!(
                "jwt.algorithm 仅支持 HS256，当前为 {}",
                self.algorithm
            ));
        }
        if env.eq_ignore_ascii_case("production") && self.secret == DEFAULT_SECRET {
            return Err(
                "生产环境禁止使用 config.yml.bak 默认 JWT 密钥，请通过 APP__JWT__SECRET 注入"
                    .to_string(),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 构造测试用 JWT 配置
    fn config(secret: &str, algorithm: &str) -> JwtConfig {
        JwtConfig {
            secret: secret.to_string(),
            algorithm: algorithm.to_string(),
            access_token_expire_minutes: 30,
            refresh_token_expire_minutes: 43_200,
        }
    }

    #[test]
    fn production_rejects_default_secret() {
        let cfg = config(DEFAULT_SECRET, "HS256");
        assert!(cfg.validate("production").is_err());
        assert!(cfg.validate("development").is_ok());
    }

    #[test]
    fn rejects_short_or_empty_secret() {
        assert!(config("short", "HS256").validate("development").is_err());
        assert!(config("   ", "HS256").validate("development").is_err());
    }

    #[test]
    fn rejects_unsupported_algorithm() {
        let secret = "0123456789abcdef0123456789abcdef";
        assert!(config(secret, "HS512").validate("development").is_err());
        assert!(config(secret, "HS256").validate("production").is_ok());
    }
}