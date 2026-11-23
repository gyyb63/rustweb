//! 请求入参校验与日期解析
//!
//! 各业务模块共用这些纯函数，校验失败统一返回 `ApiError::BadRequest`（HTTP 400），
//! 避免非法数据落库后变成 500 或静默丢失。

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use rust_decimal::Decimal;

use super::ApiError;

/// 校验正整数 ID
/// - field: 字段中文名（用于错误提示）
/// - value: 待校验 ID
pub fn require_positive_id(field: &str, value: i32) -> Result<(), ApiError> {
    if value <= 0 {
        return Err(ApiError::BadRequest(format!("{}必须为正整数", field)));
    }
    Ok(())
}

/// 校验必填文本：去除首尾空白后非空，且不超过最大字符数
/// - field: 字段中文名
/// - value: 待校验文本
/// - max_len: 最大字符数（与 MySQL varchar(n) 的字符语义一致）
pub fn require_text(field: &str, value: &str, max_len: usize) -> Result<(), ApiError> {
    if value.trim().is_empty() {
        return Err(ApiError::BadRequest(format!("{}不能为空", field)));
    }
    require_max_len(field, value, max_len)
}

/// 密码最小长度（字符数）
pub const PASSWORD_MIN_CHARS: usize = 6;

/// bcrypt 算法只使用密码的前 72 字节，超出部分会被静默截断。
/// 为避免“设置了长密码但后段无效”，这里直接按字节数限制上限。
pub const PASSWORD_MAX_BYTES: usize = 72;

/// 校验登录密码强度
///
/// - 去除首尾空白后不能为空；
/// - 至少 [`PASSWORD_MIN_CHARS`] 个字符；
/// - 不超过 [`PASSWORD_MAX_BYTES`] 字节（bcrypt 的硬性上限）。
///
/// 注意：密码本身不做 trim，空格也是有效字符；只有“全空白”会被拒绝。
pub fn require_password(field: &str, value: &str) -> Result<(), ApiError> {
    if value.trim().is_empty() {
        return Err(ApiError::BadRequest(format!("{}不能为空", field)));
    }
    if value.chars().count() < PASSWORD_MIN_CHARS {
        return Err(ApiError::BadRequest(format!(
            "{}长度不能少于 {} 个字符",
            field, PASSWORD_MIN_CHARS
        )));
    }
    if value.len() > PASSWORD_MAX_BYTES {
        return Err(ApiError::BadRequest(format!(
            "{}长度不能超过 {} 字节（约 24 个汉字）",
            field, PASSWORD_MAX_BYTES
        )));
    }
    Ok(())
}

/// 校验文本最大长度（按 Unicode 字符计数）
pub fn require_max_len(field: &str, value: &str, max_len: usize) -> Result<(), ApiError> {
    if value.chars().count() > max_len {
        return Err(ApiError::BadRequest(format!(
            "{}长度不能超过 {} 个字符",
            field, max_len
        )));
    }
    Ok(())
}

/// 校验可选文本最大长度；`None` 直接通过
pub fn optional_max_len(field: &str, value: Option<&str>, max_len: usize) -> Result<(), ApiError> {
    match value {
        Some(v) => require_max_len(field, v, max_len),
        None => Ok(()),
    }
}

/// 校验小数必须大于 0
pub fn require_positive(field: &str, value: Decimal) -> Result<(), ApiError> {
    if value <= Decimal::ZERO {
        return Err(ApiError::BadRequest(format!("{}必须大于 0", field)));
    }
    Ok(())
}

/// 校验小数不能为负数
pub fn require_non_negative(field: &str, value: Decimal) -> Result<(), ApiError> {
    if value < Decimal::ZERO {
        return Err(ApiError::BadRequest(format!("{}不能为负数", field)));
    }
    Ok(())
}

/// 校验小数不超过数据库列允许的最大值
pub fn require_max_decimal(field: &str, value: Decimal, max: Decimal) -> Result<(), ApiError> {
    if value > max {
        return Err(ApiError::BadRequest(format!("{}超出允许范围", field)));
    }
    Ok(())
}

/// 校验整数枚举取值
/// - allowed: 允许的取值列表
pub fn require_enum(field: &str, value: i32, allowed: &[i32]) -> Result<(), ApiError> {
    if !allowed.contains(&value) {
        return Err(ApiError::BadRequest(format!(
            "{}取值非法，允许值：{:?}",
            field, allowed
        )));
    }
    Ok(())
}

/// 可选文本归一化：去除首尾空白，空串转为 `None`
pub fn normalize_optional(value: Option<String>) -> Option<String> {
    value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// 解析 `YYYY-MM-DD` 日期
pub fn parse_date(field: &str, value: &str) -> Result<NaiveDate, ApiError> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| ApiError::BadRequest(format!("{}格式应为 YYYY-MM-DD", field)))
}

/// 解析 `YYYY-MM-DD` 日期并转换为当天 00:00:00（UTC）
pub fn parse_date_as_datetime(field: &str, value: &str) -> Result<DateTime<Utc>, ApiError> {
    let date = parse_date(field, value)?;
    Ok(date
        .and_hms_opt(0, 0, 0)
        .expect("00:00:00 一定是合法时间")
        .and_utc())
}

/// 解析可选日期；空字符串视为未填写
pub fn parse_optional_date(
    field: &str,
    value: Option<&str>,
) -> Result<Option<NaiveDate>, ApiError> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => parse_date(field, v).map(Some),
        None => Ok(None),
    }
}

/// 解析日期时间，兼容 RFC3339、`YYYY-MM-DD HH:MM:SS`、`YYYY-MM-DDTHH:MM:SS`、`YYYY-MM-DD`
pub fn parse_datetime(field: &str, value: &str) -> Result<DateTime<Utc>, ApiError> {
    let value = value.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(value) {
        return Ok(dt.with_timezone(&Utc));
    }
    for format in ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S"] {
        if let Ok(dt) = NaiveDateTime::parse_from_str(value, format) {
            return Ok(dt.and_utc());
        }
    }
    if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
        return Ok(date
            .and_hms_opt(0, 0, 0)
            .expect("00:00:00 一定是合法时间")
            .and_utc());
    }
    Err(ApiError::BadRequest(format!(
        "{}格式应为 YYYY-MM-DD、YYYY-MM-DD HH:MM:SS 或 RFC3339",
        field
    )))
}

/// 解析可选日期时间；空字符串视为未填写
pub fn parse_optional_datetime(
    field: &str,
    value: Option<&str>,
) -> Result<Option<DateTime<Utc>>, ApiError> {
    match value.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => parse_datetime(field, v).map(Some),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_text_rejects_blank_and_counts_chars() {
        assert!(require_text("名称", "   ", 10).is_err());
        assert!(require_text("名称", "中药材", 3).is_ok());
        assert!(require_text("名称", "中药材", 2).is_err());
    }

    #[test]
    fn password_requires_min_length_and_bcrypt_byte_limit() {
        assert!(require_password("密码", "").is_err());
        assert!(require_password("密码", "     ").is_err());
        assert!(require_password("密码", "12345").is_err());
        assert!(require_password("密码", "123456").is_ok());
        // 72 个 ASCII 字符正好达到 bcrypt 上限
        assert!(require_password("密码", &"a".repeat(72)).is_ok());
        assert!(require_password("密码", &"a".repeat(73)).is_err());
        // 24 个汉字 = 72 字节，恰好可用；25 个汉字 = 75 字节，超出上限
        assert!(require_password("密码", &"中".repeat(24)).is_ok());
        assert!(require_password("密码", &"中".repeat(25)).is_err());
    }

    #[test]
    fn required_positive_rejects_zero_and_negative() {
        assert!(require_positive("数量", Decimal::ZERO).is_err());
        assert!(require_positive("数量", -Decimal::ONE).is_err());
        assert!(require_positive("数量", Decimal::ONE).is_ok());
    }

    #[test]
    fn parse_datetime_accepts_common_formats() {
        for value in [
            "2026-11-21",
            "2026-11-21 08:30:00",
            "2026-11-21T08:30:00",
            "2026-11-21T08:30:00+08:00",
        ] {
            assert!(parse_datetime("检验日期", value).is_ok(), "{value}");
        }
    }

    #[test]
    fn parse_datetime_rejects_invalid_value() {
        assert!(parse_datetime("检验日期", "2026-02-30").is_err());
        assert!(parse_datetime("检验日期", "not-a-date").is_err());
    }

    #[test]
    fn optional_date_treats_blank_as_none() {
        assert_eq!(parse_optional_date("有效期", Some("  ")).unwrap(), None);
        assert!(parse_optional_date("有效期", Some("2026-13-01")).is_err());
    }
}
