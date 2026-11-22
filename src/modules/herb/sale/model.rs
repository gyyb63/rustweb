//! 销售 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建销售订单请求（含明细）
#[derive(Debug, Deserialize)]
pub struct CreateSaleOrderRequest {
    /// 客户 ID
    pub customer_id: i32,
    /// 销售日期
    pub sale_date: String,
    /// 订单状态（0=待出库,1=已出库,2=已取消）
    #[serde(default)]
    pub status: i32,
    /// 经手人
    pub handler: Option<String>,
    /// 备注
    pub remarks: Option<String>,
    /// 销售明细
    pub items: Vec<CreateSaleItemRequest>,
}

/// 创建销售明细请求
#[derive(Debug, Deserialize)]
pub struct CreateSaleItemRequest {
    /// 药材 ID
    pub material_id: i32,
    /// 销售数量
    pub quantity: Decimal,
    /// 单位
    pub unit: String,
    /// 单价
    pub unit_price: Decimal,
    /// 出库批次号
    pub batch_no: Option<String>,
}

/// 更新销售订单请求
#[derive(Debug, Deserialize)]
pub struct UpdateSaleOrderRequest {
    pub customer_id: Option<i32>,
    pub sale_date: Option<String>,
    pub status: Option<i32>,
    pub handler: Option<String>,
    pub remarks: Option<String>,
}

/// 销售订单查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct SaleOrderQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 单号模糊搜索
    pub keyword: Option<String>,
    /// 客户 ID 筛选
    pub customer_id: Option<i32>,
    /// 状态筛选
    pub status: Option<i32>,
}

impl SaleOrderQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 销售订单响应（含明细）
#[derive(Debug, Serialize)]
pub struct SaleOrderResponse {
    pub id: i32,
    pub order_code: String,
    pub customer_id: i32,
    /// 客户名称（由 service 层批量回填）
    pub customer_name: Option<String>,
    pub sale_date: String,
    pub total_amount: Decimal,
    pub status: i32,
    pub handler: Option<String>,
    pub remarks: Option<String>,
    pub create_time: String,
    pub update_time: String,
    /// 关联的销售明细
    #[serde(default)]
    pub items: Vec<SaleItemResponse>,
}

/// 销售明细响应
#[derive(Debug, Serialize)]
pub struct SaleItemResponse {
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
    pub create_time: String,
    pub update_time: String,
}

/// 销售订单下拉选项
#[derive(Debug, Serialize)]
pub struct SaleOrderOptionResponse {
    pub id: i32,
    pub order_code: String,
    pub customer_id: i32,
}
