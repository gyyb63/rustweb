use crate::error::ApiError;

/// bcrypt 仅处理密码的前 72 字节，超出部分会被忽略，这里统一拒绝，避免长密码被静默截断。
const BCRYPT_MAX_BYTES: usize = 72;
/// 成本因子与 Python 侧 bcrypt.gensalt() 默认成本（12）保持一致，可校验历史数据。
const BCRYPT_COST: u32 = 12;

/// 对密码进行 bcrypt 哈希，返回可直接入库的字符串；超长拒绝。
pub fn hashpass(password: &str) -> Result<String, ApiError> {
    let bytes = password.as_bytes();
    if bytes.len() > BCRYPT_MAX_BYTES {
        return Err(ApiError::bad_request("密码长度不能超过 72 字节"));
    }
    bcrypt::hash(bytes, BCRYPT_COST).map_err(|e| ApiError::internal(format!("bcrypt 哈希失败: {e}")))
}

/// 密码比对，任何异常一律视为校验失败（含 72 字节超长、脏数据哈希）。
pub fn checkpass(password: &str, hashed: &str) -> bool {
    if password.len() > BCRYPT_MAX_BYTES {
        return false;
    }
    bcrypt::verify(password, hashed).unwrap_or(false)
}