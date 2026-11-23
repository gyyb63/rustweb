//! 药材基本信息扩展实体（中医特色字段）

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "herb_base")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    #[sea_orm(column_name = "material_code")]
    pub material_code: String,
    pub latin_name: Option<String>,
    pub source_part: Option<String>,
    pub xing: Option<String>,
    pub wei: Option<String>,
    pub meridian: Option<String>,
    pub efficacy: Option<String>,
    pub indication: Option<String>,
    pub usage_dosage: Option<String>,
    pub contraindication: Option<String>,
    pub image_url: Option<String>,
    pub create_time: DateTime<Utc>,
    pub update_time: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
