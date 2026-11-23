//! 药方模板实体
//!
//! `herb_formula` 为药方主表，`herb_formula_item` 为药方明细；
//! 两者通过 `formula_id` 逻辑关联，数据库中没有物理外键。
//! 药方是可复用模板，明细只定义“每份剂量”，不含单价、不涉及患者。

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

pub mod herb_formula {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "herb_formula")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "formula_code")]
        pub formula_code: String,
        #[sea_orm(column_name = "formula_name")]
        pub formula_name: String,
        pub alias: Option<String>,
        pub efficacy: Option<String>,
        #[sea_orm(column_name = "usage_dosage")]
        pub usage_dosage: Option<String>,
        pub contraindication: Option<String>,
        pub remarks: Option<String>,
        pub status: i32,
        #[sea_orm(column_name = "create_time")]
        pub create_time: DateTime<Utc>,
        #[sea_orm(column_name = "update_time")]
        pub update_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod herb_formula_item {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "herb_formula_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "formula_id")]
        pub formula_id: i32,
        #[sea_orm(column_name = "material_id")]
        pub material_id: i32,
        pub dosage: Decimal,
        pub unit: String,
        #[sea_orm(column_name = "usage_text")]
        pub usage_text: Option<String>,
        #[sea_orm(column_name = "sort_no")]
        pub sort_no: i32,
        #[sea_orm(column_name = "create_time")]
        pub create_time: DateTime<Utc>,
        #[sea_orm(column_name = "update_time")]
        pub update_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
