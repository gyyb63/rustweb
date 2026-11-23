//! 熬药记录 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 熬药状态允许值：0=待确认, 1=已确认, 2=已取消
pub const DECOCTION_STATUSES: &[i32] = &[0, 1, 2];

/// 创建熬药记录请求
///
/// 必须选定药方和份数；后端从药方复制明细快照，此时不扣库存。
#[derive(Debug, Deserialize)]
pub struct CreateDecoctionRequest {
    /// 药方 ID（逻辑外键 -> herb_formula.id）
    pub formula_id: i32,
    /// 熬药份数（正整数，默认 1）
    #[serde(default = "default_portions")]
    pub portions: i32,
    /// 操作人
    pub operator: Option<String>,
    /// 煎煮次数（默认 1）
    #[serde(default = "default_one")]
    pub decoction_times: i32,
    /// 加水量（ml）
    pub water_amount: Option<Decimal>,
    /// 取汁量（ml）
    pub yield_amount: Option<Decimal>,
    /// 包装份数（默认 1）
    #[serde(default = "default_one")]
    pub package_count: i32,
    /// 备注
    pub remarks: Option<String>,
}

fn default_portions() -> i32 {
    1
}

fn default_one() -> i32 {
    1
}

/// 更新熬药记录请求（仅待确认可用）
#[derive(Debug, Deserialize)]
pub struct UpdateDecoctionRequest {
    pub portions: Option<i32>,
    pub operator: Option<String>,
    pub decoction_times: Option<i32>,
    pub water_amount: Option<Decimal>,
    pub yield_amount: Option<Decimal>,
    pub package_count: Option<i32>,
    pub remarks: Option<String>,
}

/// 熬药查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct DecoctionQueryParams {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 熬药编号 / 药方名 / 操作人模糊搜索
    pub keyword: Option<String>,
    /// 状态筛选
    pub status: Option<i32>,
    /// 药方 ID 筛选
    pub formula_id: Option<i32>,
}

impl DecoctionQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 熬药明细快照响应
#[derive(Debug, Serialize)]
pub struct DecoctionItemResponse {
    pub id: i32,
    pub decoction_id: i32,
    pub material_id: i32,
    /// 药材名称（快照，service 层兜底回填）
    pub material_name: String,
    pub dosage_per_portion: Decimal,
    pub total_dosage: Decimal,
    pub unit: String,
    pub usage_text: Option<String>,
    pub sort_no: i32,
    pub create_time: String,
    pub update_time: String,
}

/// 扣库明细响应
#[derive(Debug, Serialize)]
pub struct DecoctionDeductionResponse {
    pub id: i32,
    pub decoction_id: i32,
    pub decoction_item_id: i32,
    pub material_id: i32,
    /// 药材名称（service 层回填）
    pub material_name: String,
    pub inventory_id: i32,
    pub batch_no: String,
    /// 扣除数量（库存单位）
    pub quantity: Decimal,
    pub unit: String,
    pub create_time: String,
}

/// 熬药记录响应（列表与详情共用）
#[derive(Debug, Serialize)]
pub struct DecoctionResponse {
    pub id: i32,
    pub decoction_code: String,
    pub formula_id: i32,
    /// 药方名称快照
    pub formula_name: String,
    /// 熬药份数
    pub portions: i32,
    pub operator: Option<String>,
    pub decoction_times: i32,
    pub water_amount: Option<Decimal>,
    pub yield_amount: Option<Decimal>,
    pub package_count: i32,
    /// 状态：0=待确认, 1=已确认, 2=已取消
    pub status: i32,
    /// 状态中文名
    pub status_text: String,
    pub confirm_time: Option<String>,
    pub remarks: Option<String>,
    pub create_time: String,
    pub update_time: String,
    pub items: Vec<DecoctionItemResponse>,
    /// 确认熬药后写入的逐批次扣库明细
    pub deductions: Vec<DecoctionDeductionResponse>,
}

/// 状态中文名
pub fn status_text(status: i32) -> &'static str {
    match status {
        0 => "待确认",
        1 => "已确认",
        2 => "已取消",
        _ => "未知状态",
    }
}
