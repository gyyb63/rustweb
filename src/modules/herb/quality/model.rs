//! 质量检验 DTO

use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建质量检验请求
#[derive(Debug, Deserialize)]
pub struct CreateQualityInspectionRequest {
    /// 检验单号（唯一）
    pub inspection_code: String,
    /// 药材 ID
    pub material_id: i32,
    /// 检验批次号
    pub batch_no: String,
    /// 检验项目（如 农残、重金属、硫磺含量）
    pub inspection_item: String,
    /// 检验结果
    pub result: Option<String>,
    /// 是否合格（0=不合格,1=合格）
    #[serde(default)]
    pub qualified: i32,
    /// 检验人
    pub inspector: Option<String>,
    /// 检验日期
    pub inspection_date: Option<String>,
    /// 检验证书编号
    pub certificate_no: Option<String>,
}

/// 更新质量检验请求
#[derive(Debug, Deserialize)]
pub struct UpdateQualityInspectionRequest {
    pub batch_no: Option<String>,
    pub inspection_item: Option<String>,
    pub result: Option<String>,
    pub qualified: Option<i32>,
    pub inspector: Option<String>,
    pub inspection_date: Option<String>,
    pub certificate_no: Option<String>,
}

/// 质量检验查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct QualityInspectionQueryParams {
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
    /// 是否合格筛选
    pub qualified: Option<i32>,
}

impl QualityInspectionQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 质量检验响应
#[derive(Debug, Serialize)]
pub struct QualityInspectionResponse {
    pub id: i32,
    pub inspection_code: String,
    pub material_id: i32,
    /// 药材名称（由 service 层批量回填）
    pub material_name: Option<String>,
    pub batch_no: String,
    pub inspection_item: String,
    pub result: Option<String>,
    pub qualified: i32,
    pub inspector: Option<String>,
    pub inspection_date: Option<String>,
    pub certificate_no: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::modules::herb::quality::entity::Model> for QualityInspectionResponse {
    fn from(m: crate::modules::herb::quality::entity::Model) -> Self {
        Self {
            id: m.id,
            inspection_code: m.inspection_code,
            material_id: m.material_id,
            material_name: None,
            batch_no: m.batch_no,
            inspection_item: m.inspection_item,
            result: m.result,
            qualified: m.qualified,
            inspector: m.inspector,
            inspection_date: m.inspection_date.map(|dt| dt.to_rfc3339()),
            certificate_no: m.certificate_no,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 质量检验下拉选项
#[derive(Debug, Serialize)]
pub struct QualityInspectionOptionResponse {
    pub id: i32,
    pub inspection_code: String,
    pub material_id: i32,
}

impl From<crate::modules::herb::quality::entity::Model> for QualityInspectionOptionResponse {
    fn from(m: crate::modules::herb::quality::entity::Model) -> Self {
        Self {
            id: m.id,
            inspection_code: m.inspection_code,
            material_id: m.material_id,
        }
    }
}
