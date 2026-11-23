//! 单位换算引擎
//!
//! 换算规则以“有向边”形式保存在数据库中：`1 from_unit = factor to_unit`。
//! 这里在内存中构建有向图，用广度优先搜索找到“源单位 -> 目标单位”的最短路径，
//! 因此支持多跳换算（如 `钱 -> g -> kg`），也支持药材专用规则覆盖全局规则。
//!
//! 约定：
//! - `material_id = 0` 的规则是全局规则，对所有药材生效；
//! - `material_id > 0` 的规则只对指定药材生效，且优先级高于全局规则；
//! - 单位相同时直接返回 1，不查规则；
//! - 找不到路径时返回 `ApiError::BadRequest`，提示缺少哪种换算规则。

use std::collections::{HashSet, VecDeque};

use rust_decimal::Decimal;
use sea_orm::DatabaseConnection;

use crate::modules::herb::unit_conversion::entity;
use crate::modules::herb::unit_conversion::repository::UnitConversionRepository;
use crate::shared::{money, ApiError};

/// 换算规则表（只加载全局规则 + 本次涉及药材的专用规则）
pub struct ConversionTable {
    rules: Vec<entity::Model>,
}

impl ConversionTable {
    /// 从数据库加载可用规则
    pub async fn load(db: &DatabaseConnection, material_ids: &[i32]) -> Result<Self, ApiError> {
        let rules = UnitConversionRepository::find_applicable(db, material_ids).await?;
        Ok(Self { rules })
    }

    /// 仅用给定规则构建换算表（供单元测试使用）
    pub fn from_rules(rules: Vec<entity::Model>) -> Self {
        Self { rules }
    }

    /// 查询“1 源单位 = ? 目标单位”的换算系数
    ///
    /// - `material_id` 用于选择药材专用规则；0 表示只用全局规则。
    pub fn factor(
        &self,
        from_unit: &str,
        to_unit: &str,
        material_id: i32,
    ) -> Result<Decimal, ApiError> {
        let from = from_unit.trim();
        let to = to_unit.trim();
        if from.is_empty() || to.is_empty() {
            return Err(ApiError::BadRequest("单位不能为空".to_string()));
        }
        if from == to {
            return Ok(Decimal::ONE);
        }

        let mut visited = HashSet::new();
        visited.insert(from.to_string());
        let mut queue = VecDeque::new();
        queue.push_back((from.to_string(), Decimal::ONE));

        while let Some((unit, accumulated)) = queue.pop_front() {
            // 药材专用规则优先，全局规则兜底；同一优先级按 ID 稳定排序。
            let mut edges: Vec<&entity::Model> = self
                .rules
                .iter()
                .filter(|rule| rule.from_unit.trim() == unit)
                .filter(|rule| rule.material_id == 0 || rule.material_id == material_id)
                .collect();
            edges.sort_by(|a, b| {
                let a_specific = a.material_id != 0;
                let b_specific = b.material_id != 0;
                b_specific.cmp(&a_specific).then_with(|| a.id.cmp(&b.id))
            });

            for edge in edges {
                let next = edge.to_unit.trim().to_string();
                if next.is_empty() || edge.factor <= Decimal::ZERO {
                    continue;
                }
                let factor = accumulated * edge.factor;
                if next == to {
                    return Ok(factor);
                }
                if visited.insert(next.clone()) {
                    queue.push_back((next, factor));
                }
            }
        }

        Err(ApiError::BadRequest(format!(
            "药材 {} 缺少从 {} 到 {} 的单位换算规则",
            material_id, from, to
        )))
    }

    /// 判断是否存在可用换算路径
    pub fn has_path(&self, from_unit: &str, to_unit: &str, material_id: i32) -> bool {
        self.factor(from_unit, to_unit, material_id).is_ok()
    }

    /// 换算数量并四舍五入到库存精度（3 位小数）
    pub fn convert(
        &self,
        amount: Decimal,
        from_unit: &str,
        to_unit: &str,
        material_id: i32,
    ) -> Result<Decimal, ApiError> {
        let factor = self.factor(from_unit, to_unit, material_id)?;
        Ok(money::round_quantity(amount * factor))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn rule(id: i32, material_id: i32, from: &str, to: &str, factor: &str) -> entity::Model {
        entity::Model {
            id,
            material_id,
            from_unit: from.to_string(),
            to_unit: to.to_string(),
            factor: factor.parse().expect("测试因子应为合法小数"),
            remarks: None,
            create_time: Utc::now(),
            update_time: Utc::now(),
        }
    }

    fn global_table() -> ConversionTable {
        ConversionTable::from_rules(vec![
            rule(1, 0, "g", "g", "1"),
            rule(2, 0, "kg", "g", "1000"),
            rule(3, 0, "g", "kg", "0.001"),
            rule(4, 0, "mg", "g", "0.001"),
            rule(11, 0, "钱", "g", "5"),
            rule(13, 0, "斤", "kg", "0.5"),
        ])
    }

    #[test]
    fn same_unit_needs_no_rule() {
        let table = global_table();
        assert_eq!(table.factor("g", "g", 0).unwrap(), Decimal::ONE);
        assert_eq!(
            table.convert(Decimal::new(6, 0), "g", "g", 0).unwrap(),
            Decimal::new(6, 0)
        );
    }

    #[test]
    fn converts_direct_and_multi_hop() {
        let table = global_table();
        assert_eq!(table.factor("g", "kg", 0).unwrap(), Decimal::new(1, 3));
        assert_eq!(table.factor("钱", "kg", 0).unwrap(), Decimal::new(5, 3));
        assert_eq!(
            table.convert(Decimal::new(3, 0), "钱", "kg", 0).unwrap(),
            Decimal::new(15, 3)
        );
        // mg -> g -> kg 需要两跳
        assert_eq!(table.factor("mg", "kg", 0).unwrap(), Decimal::new(1, 6));
    }

    #[test]
    fn material_rule_overrides_global_rule() {
        let table = ConversionTable::from_rules(vec![
            rule(1, 0, "片", "g", "10"),
            rule(2, 5, "片", "g", "3"),
            rule(3, 0, "g", "kg", "0.001"),
        ]);
        // 川芎（id=5）使用专用规则 1片=3g，其他药材走全局 1片=10g
        assert_eq!(table.factor("片", "g", 5).unwrap(), Decimal::new(3, 0));
        assert_eq!(table.factor("片", "g", 1).unwrap(), Decimal::new(10, 0));
        assert_eq!(table.factor("片", "kg", 5).unwrap(), Decimal::new(3, 3));
    }

    #[test]
    fn missing_rule_returns_bad_request() {
        let table = global_table();
        assert!(table.factor("寸", "kg", 0).is_err());
        assert!(!table.has_path("寸", "kg", 0));
    }
}
