//! 产地-品种关联 DTO

use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建关联请求 (单条)
#[derive(Debug, Deserialize)]
pub struct CreateOriginMaterialRequest {
    pub origin_id: i32,
    pub material_id: i32,
}

/// 批量关联请求 (一个品种关联多个产地)
#[derive(Debug, Deserialize)]
pub struct BatchLinkRequest {
    pub material_id: i32,
    pub origin_ids: Vec<i32>,
}

/// 批量解除请求
#[derive(Debug, Deserialize)]
pub struct BatchUnlinkRequest {
    pub material_id: i32,
    pub origin_ids: Vec<i32>,
}

/// 关联查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct OriginMaterialQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 产地 ID 筛选
    pub origin_id: Option<i32>,
    /// 品种 ID 筛选
    pub material_id: Option<i32>,
}

impl OriginMaterialQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 关联响应
#[derive(Debug, Serialize)]
pub struct OriginMaterialResponse {
    pub id: i32,
    pub origin_id: i32,
    pub material_id: i32,
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::modules::herb::origin_material::entity::Model> for OriginMaterialResponse {
    fn from(m: crate::modules::herb::origin_material::entity::Model) -> Self {
        Self {
            id: m.id,
            origin_id: m.origin_id,
            material_id: m.material_id,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 产地带品种信息的响应
#[derive(Debug, Serialize)]
pub struct OriginWithMaterialsResponse {
    pub id: i32,
    pub origin_code: String,
    pub origin_name: String,
    pub province: Option<String>,
    pub materials: Vec<crate::modules::herb::material::model::MaterialOptionResponse>,
}

/// 品种带产地信息的响应
#[derive(Debug, Serialize)]
pub struct MaterialWithOriginsResponse {
    pub id: i32,
    pub material_code: String,
    pub material_name: String,
    pub category_id: i32,
    pub origins: Vec<crate::modules::herb::origin::model::OriginOptionResponse>,
}