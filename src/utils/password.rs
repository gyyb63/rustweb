use bcrypt::{hash_with_cost, verify, DEFAULT_COST};
use crate::myconfig::get_config;

pub fn hash_password(password: &str) -> crate::error::AppResult<String> {
    let cost = get_config().security.bcrypt_cost;
    hash_with_cost(password, cost).map_err(Into::into)
}

pub fn verify_password(password: &str, hash: &str) -> crate::error::AppResult<bool> {
    verify(password, hash).map_err(Into::into)
}

pub fn dummy_hash() -> String {
    hash_with_cost("dummy-password-for-timing-equalization", DEFAULT_COST).unwrap_or_default()
}