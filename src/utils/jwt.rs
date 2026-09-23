use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation, Algorithm};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use crate::myconfig::get_config;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub id: i32,
    pub username: String,
    pub iat: u64,
    pub exp: u64,
}

fn now_ts() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn create_token(user_id: i32, username: &str) -> crate::error::AppResult<String> {
    let cfg = crate::myconfig::get_config();
    let now = now_ts();
    let claims = Claims {
        id: user_id,
        username: username.to_string(),
        iat: now,
        exp: now + (cfg.jwt.access_token_expire_minutes as u64 * 60),
    };
    let header = Header::new(Algorithm::HS256);
    let key = EncodingKey::from_secret(cfg.jwt.secret.as_bytes());
    encode(&header, &claims, &key).map_err(Into::into)
}

pub fn verify_token(token: &str) -> crate::error::AppResult<Claims> {
    let cfg = crate::myconfig::get_config();
    let key = DecodingKey::from_secret(cfg.jwt.secret.as_bytes());
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &key, &validation)?;
    Ok(data.claims)
}

pub fn get_token_expiry(token: &str) -> crate::error::AppResult<u64> {
    let cfg = crate::myconfig::get_config();
    let key = DecodingKey::from_secret(cfg.jwt.secret.as_bytes());
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &key, &validation)?;
    Ok(data.claims.exp)
}