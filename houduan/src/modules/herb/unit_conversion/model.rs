//! 单位换算规则 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 全局规则对应的 material_id
pub const GLOBAL_MATERIAL_ID: i32 = 0;

/// 创建换算规则请求
#[derive(Debug, Deserialize)]
pub struct CreateUnitConversionRequest {
    /// 药材 ID；0 表示全局规则
    #[serde(default)]
    pub material_id: i32,
    /// 源单位
    pub from_unit: String,
    /// 目标单位
    pub to_unit: String,
    /// 换算系数：1 源单位 = factor 目标单位
    pub factor: Decimal,
    /// 备注
    pub remarks: Option<String>,
}

/// 更新换算规则请求
#[derive(Debug, Deserialize)]
pub struct UpdateUnitConversionRequest {
    pub material_id: Option<i32>,
    pub from_unit: Option<String>,
    pub to_unit: Option<String>,
    pub factor: Option<Decimal>,
    pub remarks: Option<String>,
}

/// 换算规则查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct UnitConversionQueryParams {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 单位关键词（匹配源单位或目标单位）
    pub keyword: Option<String>,
    /// 药材 ID 筛选；0=只看全局规则
    pub material_id: Option<i32>,
}

impl UnitConversionQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 换算规则响应
#[derive(Debug, Serialize)]
pub struct UnitConversionResponse {
    pub id: i32,
    pub material_id: i32,
    /// 药材名称（material_id=0 时显示“全局规则”）
    pub material_name: String,
    pub from_unit: String,
    pub to_unit: String,
    pub factor: Decimal,
    pub remarks: Option<String>,
    pub create_time: String,
    pub update_time: String,
}
