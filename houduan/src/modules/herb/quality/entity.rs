//! 质量检验实体

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "quality_inspection")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(column_name = "inspection_code")]
    pub inspection_code: String,
    #[sea_orm(column_name = "material_id")]
    pub material_id: i32,
    #[sea_orm(column_name = "batch_no")]
    pub batch_no: String,
    pub inspection_item: String,
    pub result: Option<String>,
    pub qualified: i32,
    pub inspector: Option<String>,
    pub inspection_date: Option<DateTime<Utc>>,
    pub certificate_no: Option<String>,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
