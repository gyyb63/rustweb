//! 批次溯源扩展实体
//!
//! `herb_batch` 是 `inventory` 的批次扩展表：
//! - 批次身份仍由 `(material_id, batch_no)` 确定；
//! - 本表只保存产地、供应商、批次状态、备注等溯源信息；
//! - 全部使用逻辑外键，数据库中没有物理 FOREIGN KEY。

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "herb_batch")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    /// 药材 ID（逻辑外键 -> herb_material.id）
    #[sea_orm(column_name = "material_id")]
    pub material_id: i32,
    /// 批次号
    #[sea_orm(column_name = "batch_no")]
    pub batch_no: String,
    /// 本批产地 ID（逻辑外键 -> herb_origin.id）
    #[sea_orm(column_name = "origin_id")]
    pub origin_id: Option<i32>,
    /// 本批供应商 ID（逻辑外键 -> supplier.id）
    #[sea_orm(column_name = "supplier_id")]
    pub supplier_id: Option<i32>,
    /// 批次状态：0=在库, 1=已出库, 2=已封存, 3=已售罄
    #[sea_orm(column_name = "batch_status")]
    pub batch_status: i32,
    /// 备注
    pub remarks: Option<String>,
    #[sea_orm(column_name = "create_time")]
    pub create_time: DateTime<Utc>,
    #[sea_orm(column_name = "update_time")]
    pub update_time: DateTime<Utc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
