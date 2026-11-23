//! 库存实体

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "inventory")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(column_name = "material_id")]
    pub material_id: i32,
    #[sea_orm(column_name = "batch_no")]
    pub batch_no: String,
    pub quantity: Decimal,
    pub available_quantity: Decimal,
    pub unit: String,
    pub unit_price: Decimal,
    pub in_date: Option<DateTime<Utc>>,
    pub expiry_date: Option<chrono::NaiveDate>,
    pub location: Option<String>,
    pub status: i32,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
