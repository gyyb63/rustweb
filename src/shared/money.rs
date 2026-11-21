//! 金额与数量精度统一
//!
//! 数据库口径（见 `sql/business.sql`）：
//! - 明细数量 `quantity`：decimal(12,3)
//! - 明细单价 `unit_price`：decimal(12,4)
//! - 明细小计 `total_price`：decimal(12,4)，业务上按“分”记账，写入 2 位小数
//! - 表头合计 `total_amount`：decimal(12,2)
//!
//! 统一规则：数量和单价先对齐数据库精度，行小计按分四舍五入，
//! 表头合计直接累加各行小计，保证“表头金额 = 明细小计之和”。

use rust_decimal::{Decimal, RoundingStrategy};

/// 数量小数位（对齐 decimal(12,3)）
pub const QUANTITY_SCALE: u32 = 3;
/// 单价小数位（对齐 decimal(12,4)）
pub const UNIT_PRICE_SCALE: u32 = 4;
/// 金额小数位（分）
pub const MONEY_SCALE: u32 = 2;

/// 按指定小数位四舍五入（0.5 远离零，符合财务习惯）
fn round(value: Decimal, scale: u32) -> Decimal {
    value.round_dp_with_strategy(scale, RoundingStrategy::MidpointAwayFromZero)
}

/// 对齐数量精度
pub fn round_quantity(value: Decimal) -> Decimal {
    round(value, QUANTITY_SCALE)
}

/// 对齐单价精度
pub fn round_unit_price(value: Decimal) -> Decimal {
    round(value, UNIT_PRICE_SCALE)
}

/// 对齐金额精度（分）
pub fn round_money(value: Decimal) -> Decimal {
    round(value, MONEY_SCALE)
}

/// 计算行小计：数量 × 单价，按分四舍五入
pub fn line_total(quantity: Decimal, unit_price: Decimal) -> Decimal {
    round_money(round_quantity(quantity) * round_unit_price(unit_price))
}

/// decimal(12,3) 允许的最大数量
pub fn max_quantity() -> Decimal {
    Decimal::new(999_999_999_999, 3)
}

/// decimal(12,4) 允许的最大单价
pub fn max_unit_price() -> Decimal {
    Decimal::new(999_999_999_999, 4)
}

/// decimal(12,4) 允许的最大行小计
pub fn max_item_total() -> Decimal {
    Decimal::new(999_999_999_999, 4)
}

/// decimal(12,2) 允许的最大表头合计
pub fn max_order_total() -> Decimal {
    Decimal::new(999_999_999_999, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_total_rounds_to_cent() {
        // 1.5 × 0.3333 = 0.49995 → 0.50
        assert_eq!(
            line_total(Decimal::new(15, 1), Decimal::new(3333, 4)),
            Decimal::new(50, 2)
        );
        // 1.235 → 1.24（0.5 远离零）
        assert_eq!(round_money(Decimal::new(1235, 3)), Decimal::new(124, 2));
        // 1.234 → 1.23
        assert_eq!(round_money(Decimal::new(1234, 3)), Decimal::new(123, 2));
    }

    #[test]
    fn quantity_and_unit_price_align_database_scale() {
        assert_eq!(
            round_quantity(Decimal::new(12349, 4)),
            Decimal::new(1235, 3)
        );
        assert_eq!(
            round_unit_price(Decimal::new(123456, 5)),
            Decimal::new(12346, 4)
        );
    }

    #[test]
    fn max_values_match_column_precision() {
        assert_eq!(max_quantity().to_string(), "999999999.999");
        assert_eq!(max_unit_price().to_string(), "99999999.9999");
        assert_eq!(max_item_total().to_string(), "99999999.9999");
        assert_eq!(max_order_total().to_string(), "9999999999.99");
    }
}
