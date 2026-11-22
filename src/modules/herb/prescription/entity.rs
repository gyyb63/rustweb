//! 处方调剂实体
//!
//! `prescription` 为处方主表，`prescription_item` 为处方明细；
//! 两者通过 `prescription_id` 逻辑关联，数据库中没有物理外键。

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

pub mod prescription {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "prescription")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "prescription_code")]
        pub prescription_code: String,
        #[sea_orm(column_name = "patient_name")]
        pub patient_name: String,
        #[sea_orm(column_name = "patient_phone")]
        pub patient_phone: Option<String>,
        #[sea_orm(column_name = "doctor_name")]
        pub doctor_name: Option<String>,
        #[sea_orm(column_name = "pharmacist_name")]
        pub pharmacist_name: Option<String>,
        pub status: i32,
        #[sea_orm(column_name = "total_amount")]
        pub total_amount: Decimal,
        #[sea_orm(column_name = "prescribed_at")]
        pub prescribed_at: DateTime<Utc>,
        #[sea_orm(column_name = "completed_at")]
        pub completed_at: Option<DateTime<Utc>>,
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

pub mod prescription_item {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "prescription_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "prescription_id")]
        pub prescription_id: i32,
        #[sea_orm(column_name = "material_id")]
        pub material_id: i32,
        pub dosage: Decimal,
        pub unit: String,
        #[sea_orm(column_name = "unit_price")]
        pub unit_price: Decimal,
        pub amount: Decimal,
        #[sea_orm(column_name = "usage_text")]
        pub usage_text: Option<String>,
        #[sea_orm(column_name = "create_time")]
        pub create_time: DateTime<Utc>,
        #[sea_orm(column_name = "update_time")]
        pub update_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
