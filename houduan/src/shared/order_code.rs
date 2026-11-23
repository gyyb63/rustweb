//! 单据号生成与唯一冲突判定
//!
//! 单号格式：`前缀_yyyyMMddHHmmss_4位进程内序号+6位随机后缀`，
//! 以 "SO" 为例共 28 个字符，与 `purchase_order.order_code` /
//! `sale_order.order_code` 的 varchar(30) 对齐（预留 2 个字符余量）。
//!
//! 唯一性分三层保障：
//! 1. 进程内单调递增序号：同一进程内绝不重复；
//! 2. 随机后缀：降低跨进程/重启后的碰撞概率；
//! 3. 数据库唯一索引 + 调用方冲突重试（[`MAX_ATTEMPTS`]）。

use std::sync::atomic::{AtomicU64, Ordering};

use chrono::Utc;
use uuid::Uuid;

/// 单号生成最大尝试次数（含首次）
pub const MAX_ATTEMPTS: usize = 5;

/// 进程内序号，从 0 开始单调递增
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// base36 字符表（小写）
const BASE36: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";

/// 将数值转为固定宽度的 base36 字符串（超出宽度时取低位）
fn encode_base36(mut value: u64, width: usize) -> String {
    let mut buf = vec![b'0'; width];
    for slot in buf.iter_mut().rev() {
        *slot = BASE36[(value % 36) as usize];
        value /= 36;
    }
    String::from_utf8(buf).expect("base36 字符均为 ASCII")
}

/// 生成单据号
/// - prefix: 业务前缀，如 "SO" / "PO"（建议不超过 4 个字符）
/// - 返回: 形如 `SO_20261121123045_00a11a2b3c` 的单号
pub fn generate(prefix: &str) -> String {
    let random = Uuid::new_v4().simple().to_string();
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!(
        "{}_{}_{}{}",
        prefix,
        Utc::now().format("%Y%m%d%H%M%S"),
        encode_base36(sequence, 4),
        &random[..6]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_code_fits_column_and_has_prefix() {
        let code = generate("SO");
        assert!(code.starts_with("SO_"));
        assert!(code.len() <= 30);
    }

    #[test]
    fn generated_codes_are_unique_in_a_batch() {
        let mut codes: Vec<String> = (0..1000).map(|_| generate("PO")).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 1000);
    }

    #[test]
    fn base36_keeps_low_digits_when_overflow() {
        assert_eq!(encode_base36(0, 4), "0000");
        assert_eq!(encode_base36(35, 4), "000z");
        assert_eq!(encode_base36(36, 4), "0010");
        // 36^4 = 1679616，回绕后取低 4 位
        assert_eq!(encode_base36(1_679_616, 4), "0000");
    }
}
