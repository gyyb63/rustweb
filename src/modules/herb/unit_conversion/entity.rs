//! 单位换算规则实体
//!
//! `material_id = 0` 表示全局规则；大于 0 表示仅对指定药材生效。
//! 换算系数含义：`1 from_unit = factor to_unit`。
//! 表间关系全部由应用层维护，数据库没有物理外键。

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "herb_unit_conversion")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(column_name = "material_id")]
    pub material_id: i32,
    #[sea_orm(column_name = "from_unit")]
    pub from_unit: String,
    #[sea_orm(column_name = "to_unit")]
    pub to_unit: String,
    pub factor: Decimal,
    pub remarks: Option<String>,
    #[sea_orm(column_name = "create_time")]
    pub create_time: DateTime<Utc>,
    #[sea_orm(column_name = "update_time")]
    pub update_time: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
