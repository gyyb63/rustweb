//! 药材基本信息扩展 DTO

use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建药材基本信息请求
#[derive(Debug, Deserialize)]
pub struct CreateHerbBaseRequest {
    /// 药材编码（唯一，关联 herb_material.material_code）
    pub material_code: String,
    /// 拉丁学名
    pub latin_name: Option<String>,
    /// 药用部位（根、茎、叶、花、果实、种子等）
    pub source_part: Option<String>,
    /// 性（寒/热/温/凉/平）
    pub xing: Option<String>,
    /// 味（酸/苦/甘/辛/咸/淡）
    pub wei: Option<String>,
    /// 归经（如 入肺经、入脾经，逗号分隔）
    pub meridian: Option<String>,
    /// 功效（如 补气养血、活血化瘀、清热解毒）
    pub efficacy: Option<String>,
    /// 主治（适用症状）
    pub indication: Option<String>,
    /// 用法与用量
    pub usage_dosage: Option<String>,
    /// 禁忌（如 孕妇忌用、与某药同用禁忌）
    pub contraindication: Option<String>,
    /// 药材图片 URL
    pub image_url: Option<String>,
}

/// 更新药材基本信息请求
#[derive(Debug, Deserialize)]
pub struct UpdateHerbBaseRequest {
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
}

/// 药材基本信息查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct HerbBaseQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 药材编码模糊搜索
    pub keyword: Option<String>,
}

impl HerbBaseQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 药材基本信息响应
#[derive(Debug, Serialize)]
pub struct HerbBaseResponse {
    pub id: i32,
    pub material_code: String,
    /// 药材名称（按 material_code 关联 herb_material 回填）
    pub material_name: Option<String>,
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
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::modules::herb::herb_base::entity::Model> for HerbBaseResponse {
    fn from(m: crate::modules::herb::herb_base::entity::Model) -> Self {
        Self {
            id: m.id,
            material_code: m.material_code,
            material_name: None,
            latin_name: m.latin_name,
            source_part: m.source_part,
            xing: m.xing,
            wei: m.wei,
            meridian: m.meridian,
            efficacy: m.efficacy,
            indication: m.indication,
            usage_dosage: m.usage_dosage,
            contraindication: m.contraindication,
            image_url: m.image_url,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 药材基本信息下拉选项
#[derive(Debug, Serialize)]
pub struct HerbBaseOptionResponse {
    pub id: i32,
    pub material_code: String,
}

impl From<crate::modules::herb::herb_base::entity::Model> for HerbBaseOptionResponse {
    fn from(m: crate::modules::herb::herb_base::entity::Model) -> Self {
        Self {
            id: m.id,
            material_code: m.material_code,
        }
    }
}
