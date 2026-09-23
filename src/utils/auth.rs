use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::CONFIG;

/// JWT 载荷：仅承载 id/username，与 Python 侧一致（权限绝不写入 token）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub id: i32,
    pub username: String,
    pub iat: u64,
    pub exp: u64,
}

fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 已登出 token 黑名单（内存存储，进程重启后清空）：token -> 过期时间戳。
static TOKEN_BLACKLIST: Lazy<Mutex<HashMap<String, u64>>> = Lazy::new(|| Mutex::new(HashMap::new()));

pub fn create_token(user_id: i32, username: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let now = now_ts();
    let claims = Claims {
        id: user_id,
        username: username.to_string(),
        iat: now,
        exp: now + CONFIG.access_token_expire_seconds() as u64,
    };
    encode(
        &Header::new(jsonwebtoken::Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(CONFIG.jwt_secret_bytes()),
    )
}

/// 校验 token：有效返回载荷，无效/过期/已登出返回 None（不向日志输出 token 内容）。
pub fn verify_token(token: &str) -> Option<Claims> {
    let result = decode::<Claims>(
        token,
        &DecodingKey::from_secret(CONFIG.jwt_secret_bytes()),
        &Validation::new(jsonwebtoken::Algorithm::HS256),
    );
    let payload = match result {
        Ok(data) => data.claims,
        Err(_) => return None,
    };
    if is_token_blacklisted(token) {
        return None;
    }
    Some(payload)
}

fn is_token_blacklisted(token: &str) -> bool {
    let mut map = TOKEN_BLACKLIST.lock().unwrap();
    map.retain(|_, exp| *exp > now_ts());
    map.contains_key(token)
}

/// 登出时将 token 加入黑名单，并顺带清理已过期条目；无效 token 静默忽略。
pub fn blacklist_token(token: &str) {
    if let Ok(data) = decode::<Claims>(
        token,
        &DecodingKey::from_secret(CONFIG.jwt_secret_bytes()),
        &Validation::new(jsonwebtoken::Algorithm::HS256),
    ) {
        let mut map = TOKEN_BLACKLIST.lock().unwrap();
        map.retain(|_, exp| *exp > now_ts());
        map.insert(token.to_string(), data.claims.exp);
    }
}

/// 清空黑名单（测试隔离用）。
pub fn clear_blacklist() {
    TOKEN_BLACKLIST.lock().unwrap().clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_roundtrip() {
        let token = create_token(1, "admin").unwrap();
        let claims = verify_token(&token).unwrap();
        assert_eq!(claims.id, 1);
        assert_eq!(claims.username, "admin");
        blacklist_token(&token);
        assert!(verify_token(&token).is_none());
    }
}