//! 熬药记录实体
//!
//! `herb_decoction` 为熬药主表，`herb_decoction_item` 为从药方复制的明细快照，
//! `herb_decoction_deduction` 为确认熬药时逐批次写入的扣库明细。
//! 三者均通过逻辑外键关联，数据库中没有物理外键。

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

pub mod herb_decoction {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "herb_decoction")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "decoction_code")]
        pub decoction_code: String,
        #[sea_orm(column_name = "formula_id")]
        pub formula_id: i32,
        #[sea_orm(column_name = "formula_name")]
        pub formula_name: String,
        pub portions: i32,
        pub operator: Option<String>,
        #[sea_orm(column_name = "decoction_times")]
        pub decoction_times: i32,
        #[sea_orm(column_name = "water_amount")]
        pub water_amount: Option<Decimal>,
        #[sea_orm(column_name = "yield_amount")]
        pub yield_amount: Option<Decimal>,
        #[sea_orm(column_name = "package_count")]
        pub package_count: i32,
        pub status: i32,
        #[sea_orm(column_name = "confirm_time")]
        pub confirm_time: Option<DateTime<Utc>>,
        pub remarks: Option<String>,
        #[sea_orm(column_name = "create_time")]
        pub create_time: DateTime<Utc>,
        #[sea_orm(column_name = "update_time")]
        pub update_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod herb_decoction_item {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "herb_decoction_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "decoction_id")]
        pub decoction_id: i32,
        #[sea_orm(column_name = "material_id")]
        pub material_id: i32,
        #[sea_orm(column_name = "material_name")]
        pub material_name: Option<String>,
        #[sea_orm(column_name = "dosage_per_portion")]
        pub dosage_per_portion: Decimal,
        #[sea_orm(column_name = "total_dosage")]
        pub total_dosage: Decimal,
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

pub mod herb_decoction_deduction {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "herb_decoction_deduction")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "decoction_id")]
        pub decoction_id: i32,
        #[sea_orm(column_name = "decoction_item_id")]
        pub decoction_item_id: i32,
        #[sea_orm(column_name = "material_id")]
        pub material_id: i32,
        #[sea_orm(column_name = "inventory_id")]
        pub inventory_id: i32,
        #[sea_orm(column_name = "batch_no")]
        pub batch_no: String,
        pub quantity: Decimal,
        pub unit: String,
        #[sea_orm(column_name = "create_time")]
        pub create_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
