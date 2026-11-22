//! 批次溯源 DTO
//!
//! 列表以库存批次为视角，扩展表的产地 / 供应商 / 批次状态缺失时按默认值返回。

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 批次溯源查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct TraceabilityQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 批次号 / 药材名称模糊搜索
    pub keyword: Option<String>,
    /// 药材 ID 筛选
    pub material_id: Option<i32>,
    /// 产地 ID 筛选
    pub origin_id: Option<i32>,
    /// 批次状态筛选（0=在库,1=已出库,2=已封存,3=已售罄）
    pub status: Option<i32>,
}

impl TraceabilityQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 批次溯源列表项
#[derive(Debug, Serialize)]
pub struct TraceabilityResponse {
    /// 库存记录 ID（批次在系统中的主键）
    pub id: i32,
    /// 药材 ID
    pub material_id: i32,
    /// 药材名称
    pub material_name: String,
    /// 批次号
    pub batch_no: String,
    /// 产地 ID（NULL=未登记）
    pub origin_id: Option<i32>,
    /// 产地名称
    pub origin_name: Option<String>,
    /// 供应商 ID（NULL=未登记）
    pub supplier_id: Option<i32>,
    /// 供应商名称
    pub supplier_name: Option<String>,
    /// 批次状态：0=在库, 1=已出库, 2=已封存, 3=已售罄
    pub batch_status: i32,
    /// 质检汇总：0=待检, 1=合格, 2=不合格
    pub qc_status: i32,
    /// 库存数量
    pub quantity: Decimal,
    /// 可用数量
    pub available_quantity: Decimal,
    /// 单位
    pub unit: String,
    /// 单价
    pub unit_price: Decimal,
    /// 入库日期
    pub in_date: Option<String>,
    /// 有效期至
    pub expiry_date: Option<String>,
    /// 库位
    pub location: Option<String>,
    /// 批次备注
    pub remarks: Option<String>,
    /// 批次信息更新时间
    pub update_time: String,
}

/// 批次溯源详情（批次信息 + 质检 / 采购 / 销售记录）
#[derive(Debug, Serialize)]
pub struct TraceabilityDetailResponse {
    /// 批次基础信息（序列化时平铺，前端可直接读取 batch_no 等字段）
    #[serde(flatten)]
    pub batch: TraceabilityResponse,
    /// 该批次的质检记录
    pub quality_records: Vec<TraceQualityRecord>,
    /// 该批次的采购记录
    pub purchase_records: Vec<TracePurchaseRecord>,
    /// 该批次的销售记录
    pub sale_records: Vec<TraceSaleRecord>,
}

/// 溯源详情中的质检记录
#[derive(Debug, Serialize)]
pub struct TraceQualityRecord {
    pub id: i32,
    pub inspection_code: String,
    pub inspection_item: String,
    pub result: Option<String>,
    pub qualified: i32,
    pub inspector: Option<String>,
    pub inspection_date: Option<String>,
    pub certificate_no: Option<String>,
}

/// 溯源详情中的采购记录
#[derive(Debug, Serialize)]
pub struct TracePurchaseRecord {
    pub item_id: i32,
    pub order_code: String,
    pub supplier_name: Option<String>,
    pub purchase_date: String,
    pub quantity: Decimal,
    pub unit: String,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub status: i32,
}

/// 溯源详情中的销售记录
#[derive(Debug, Serialize)]
pub struct TraceSaleRecord {
    pub item_id: i32,
    pub order_code: String,
    pub customer_name: Option<String>,
    pub sale_date: String,
    pub quantity: Decimal,
    pub unit: String,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub status: i32,
}

/// 更新批次溯源信息请求
///
/// `origin_id` / `supplier_id` 使用双层 Option：
/// - 字段缺省：不修改；
/// - 显式传 `null`：清空为未登记；
/// - 传正整数：改为指定产地 / 供应商。
#[derive(Debug, Deserialize)]
pub struct UpdateTraceabilityRequest {
    pub origin_id: Option<Option<i32>>,
    pub supplier_id: Option<Option<i32>>,
    pub batch_status: Option<i32>,
    pub remarks: Option<String>,
}
