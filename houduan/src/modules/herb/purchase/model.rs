//! 采购 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建采购订单请求（含明细）
#[derive(Debug, Deserialize)]
pub struct CreatePurchaseOrderRequest {
    /// 供应商 ID
    pub supplier_id: i32,
    /// 采购日期
    pub purchase_date: String,
    /// 订单状态（0=待审核,1=已审核,2=已入库,3=已取消）
    #[serde(default)]
    pub status: i32,
    /// 经手人
    pub handler: Option<String>,
    /// 备注
    pub remarks: Option<String>,
    /// 采购明细
    pub items: Vec<CreatePurchaseItemRequest>,
}

/// 创建采购明细请求
#[derive(Debug, Deserialize)]
pub struct CreatePurchaseItemRequest {
    /// 药材 ID
    pub material_id: i32,
    /// 采购数量
    pub quantity: Decimal,
    /// 单位
    pub unit: String,
    /// 单价
    pub unit_price: Decimal,
    /// 批次号
    pub batch_no: Option<String>,
    /// 生产日期
    pub production_date: Option<String>,
    /// 有效期至
    pub expiry_date: Option<String>,
}

/// 更新采购订单请求
#[derive(Debug, Deserialize)]
pub struct UpdatePurchaseOrderRequest {
    pub supplier_id: Option<i32>,
    pub purchase_date: Option<String>,
    pub status: Option<i32>,
    pub handler: Option<String>,
    pub remarks: Option<String>,
}

/// 采购订单查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct PurchaseOrderQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 单号模糊搜索
    pub keyword: Option<String>,
    /// 供应商 ID 筛选
    pub supplier_id: Option<i32>,
    /// 状态筛选
    pub status: Option<i32>,
}

impl PurchaseOrderQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 采购订单响应（含明细）
#[derive(Debug, Serialize)]
pub struct PurchaseOrderResponse {
    pub id: i32,
    pub order_code: String,
    pub supplier_id: i32,
    /// 供应商名称（由 service 层批量回填）
    pub supplier_name: Option<String>,
    pub purchase_date: String,
    pub total_amount: Decimal,
    pub status: i32,
    pub handler: Option<String>,
    pub remarks: Option<String>,
    pub create_time: String,
    pub update_time: String,
    /// 关联的采购明细
    #[serde(default)]
    pub items: Vec<PurchaseItemResponse>,
}

/// 采购明细响应
#[derive(Debug, Serialize)]
pub struct PurchaseItemResponse {
    pub id: i32,
    pub order_id: i32,
    pub material_id: i32,
    /// 药材名称（由 service 层批量回填）
    pub material_name: Option<String>,
    pub quantity: Decimal,
    pub unit: String,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub batch_no: Option<String>,
    pub production_date: Option<String>,
    pub expiry_date: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

/// 采购订单下拉选项
#[derive(Debug, Serialize)]
pub struct PurchaseOrderOptionResponse {
    pub id: i32,
    pub order_code: String,
    pub supplier_id: i32,
}
