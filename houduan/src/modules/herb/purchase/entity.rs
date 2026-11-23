//! 采购订单与采购明细实体

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

pub mod purchase_order {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "purchase_order")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "order_code")]
        pub order_code: String,
        #[sea_orm(column_name = "supplier_id")]
        pub supplier_id: i32,
        pub purchase_date: DateTime<Utc>,
        pub total_amount: Decimal,
        pub status: i32,
        pub handler: Option<String>,
        pub remarks: Option<String>,
        pub create_time: DateTime<Utc>,
        pub update_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

pub mod purchase_item {
    use super::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
    #[sea_orm(table_name = "purchase_item")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_name = "order_id")]
        pub order_id: i32,
        #[sea_orm(column_name = "material_id")]
        pub material_id: i32,
        pub quantity: Decimal,
        pub unit: String,
        pub unit_price: Decimal,
        pub total_price: Decimal,
        pub batch_no: Option<String>,
        pub production_date: Option<NaiveDate>,
        pub expiry_date: Option<NaiveDate>,
        pub create_time: DateTime<Utc>,
        pub update_time: DateTime<Utc>,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}
