//! 库存 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建库存请求
#[derive(Debug, Deserialize)]
pub struct CreateInventoryRequest {
    /// 药材 ID
    pub material_id: i32,
    /// 批次号
    pub batch_no: String,
    /// 库存数量
    pub quantity: Decimal,
    /// 可用数量
    #[serde(default)]
    pub available_quantity: Decimal,
    /// 单位
    pub unit: String,
    /// 单价
    #[serde(default)]
    pub unit_price: Decimal,
    /// 入库日期
    pub in_date: Option<String>,
    /// 有效期至
    pub expiry_date: Option<String>,
    /// 库位
    pub location: Option<String>,
    /// 库存状态（0=正常,1=预警,2=缺货）
    #[serde(default)]
    pub status: i32,
}

/// 更新库存请求
#[derive(Debug, Deserialize)]
pub struct UpdateInventoryRequest {
    pub material_id: Option<i32>,
    pub batch_no: Option<String>,
    pub quantity: Option<Decimal>,
    pub available_quantity: Option<Decimal>,
    pub unit: Option<String>,
    pub unit_price: Option<Decimal>,
    pub in_date: Option<String>,
    pub expiry_date: Option<String>,
    pub location: Option<String>,
    pub status: Option<i32>,
}

/// 库存查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct InventoryQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 药材 ID 筛选
    pub material_id: Option<i32>,
    /// 批次号模糊搜索
    pub batch_no: Option<String>,
    /// 库存状态筛选
    pub status: Option<i32>,
}

impl InventoryQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 库存响应
#[derive(Debug, Serialize)]
pub struct InventoryResponse {
    pub id: i32,
    pub material_id: i32,
    /// 药材名称（由 service 层批量回填）
    pub material_name: Option<String>,
    pub batch_no: String,
    pub quantity: Decimal,
    pub available_quantity: Decimal,
    pub unit: String,
    pub unit_price: Decimal,
    pub in_date: Option<String>,
    pub expiry_date: Option<String>,
    pub location: Option<String>,
    pub status: i32,
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::modules::herb::inventory::entity::Model> for InventoryResponse {
    fn from(m: crate::modules::herb::inventory::entity::Model) -> Self {
        Self {
            id: m.id,
            material_id: m.material_id,
            material_name: None,
            batch_no: m.batch_no,
            quantity: m.quantity,
            available_quantity: m.available_quantity,
            unit: m.unit,
            unit_price: m.unit_price,
            in_date: m.in_date.map(|dt| dt.to_rfc3339()),
            expiry_date: m.expiry_date.map(|d| d.format("%Y-%m-%d").to_string()),
            location: m.location,
            status: m.status,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 库存下拉选项
#[derive(Debug, Serialize)]
pub struct InventoryOptionResponse {
    pub id: i32,
    pub material_id: i32,
    pub batch_no: String,
}

impl From<crate::modules::herb::inventory::entity::Model> for InventoryOptionResponse {
    fn from(m: crate::modules::herb::inventory::entity::Model) -> Self {
        Self {
            id: m.id,
            material_id: m.material_id,
            batch_no: m.batch_no,
        }
    }
}
