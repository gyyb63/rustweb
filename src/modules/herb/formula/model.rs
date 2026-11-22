//! 药方模板 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 药方状态允许值：0=启用, 1=停用
pub const FORMULA_STATUSES: &[i32] = &[0, 1];

/// 明细默认单位
fn default_unit() -> String {
    "g".to_string()
}

/// 药方明细请求（新建 / 更新共用）
#[derive(Debug, Clone, Deserialize)]
pub struct FormulaItemRequest {
    /// 药材 ID（逻辑外键 -> herb_material.id）
    pub material_id: i32,
    /// 每份剂量
    pub dosage: Decimal,
    /// 单位（默认 g）
    #[serde(default = "default_unit")]
    pub unit: String,
    /// 特殊煎法（先煎/后下/另煎等）
    pub usage_text: Option<String>,
    /// 排序号
    #[serde(default)]
    pub sort_no: i32,
}

/// 创建药方请求
#[derive(Debug, Deserialize)]
pub struct CreateFormulaRequest {
    /// 药方名称
    pub formula_name: String,
    /// 别名
    pub alias: Option<String>,
    /// 功效
    pub efficacy: Option<String>,
    /// 用法用量
    pub usage_dosage: Option<String>,
    /// 禁忌
    pub contraindication: Option<String>,
    /// 备注
    pub remarks: Option<String>,
    /// 状态（0=启用,1=停用；默认启用）
    #[serde(default)]
    pub status: i32,
    /// 药方明细（至少一味）
    pub items: Vec<FormulaItemRequest>,
}

/// 更新药方请求
///
/// 全量字段可选；`items` 为 `None` 时表示不改动明细。
#[derive(Debug, Deserialize)]
pub struct UpdateFormulaRequest {
    pub formula_name: Option<String>,
    pub alias: Option<String>,
    pub efficacy: Option<String>,
    pub usage_dosage: Option<String>,
    pub contraindication: Option<String>,
    pub remarks: Option<String>,
    pub status: Option<i32>,
    pub items: Option<Vec<FormulaItemRequest>>,
}

/// 药方查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct FormulaQueryParams {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 药方编号 / 药方名称 / 别名模糊搜索
    pub keyword: Option<String>,
    /// 状态筛选
    pub status: Option<i32>,
}

impl FormulaQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 药方明细响应
#[derive(Debug, Serialize)]
pub struct FormulaItemResponse {
    pub id: i32,
    pub formula_id: i32,
    pub material_id: i32,
    /// 药材名称（service 层回填）
    pub material_name: String,
    pub dosage: Decimal,
    pub unit: String,
    pub usage_text: Option<String>,
    pub sort_no: i32,
    pub create_time: String,
    pub update_time: String,
}

/// 药方响应（列表与详情共用）
#[derive(Debug, Serialize)]
pub struct FormulaResponse {
    pub id: i32,
    pub formula_code: String,
    pub formula_name: String,
    pub alias: Option<String>,
    pub efficacy: Option<String>,
    pub usage_dosage: Option<String>,
    pub contraindication: Option<String>,
    pub remarks: Option<String>,
    /// 状态：0=启用, 1=停用
    pub status: i32,
    /// 状态中文名
    pub status_text: String,
    /// 药味数
    pub item_count: usize,
    pub create_time: String,
    pub update_time: String,
    pub items: Vec<FormulaItemResponse>,
}

/// 药方下拉选项（熬药创建页使用）
#[derive(Debug, Serialize)]
pub struct FormulaOption {
    pub id: i32,
    pub formula_code: String,
    pub formula_name: String,
    /// 药味数
    pub item_count: usize,
}

/// 状态中文名
pub fn status_text(status: i32) -> &'static str {
    match status {
        0 => "启用",
        1 => "停用",
        _ => "未知状态",
    }
}
