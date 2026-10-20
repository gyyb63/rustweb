//! 品种 DTO

use serde::{Deserialize, Serialize};
use crate::herb::common::PageParams;

/// 创建品种请求
#[derive(Debug, Deserialize)]
pub struct CreateMaterialRequest {
    /// 品种编码（唯一）
    pub material_code: String,
    /// 品种名称
    pub material_name: String,
    /// 分类 ID (0=未归类)
    #[serde(default)]
    pub category_id: i32,
    /// 描述
    pub description: Option<String>,
    /// 状态 (0=启用, 1=停用)
    #[serde(default)]
    pub status: i32,
}

/// 更新品种请求
#[derive(Debug, Deserialize)]
pub struct UpdateMaterialRequest {
    pub material_name: Option<String>,
    pub category_id: Option<i32>,
    pub description: Option<String>,
    pub status: Option<i32>,
}

/// 品种查询参数
#[derive(Debug, Deserialize)]
pub struct MaterialQueryParams {
    #[serde(flatten)]
    pub page: PageParams,
    /// 分类 ID 筛选
    pub category_id: Option<i32>,
    /// 状态筛选
    pub status: Option<i32>,
    /// 关键词搜索 (名称/编码)
    pub keyword: Option<String>,
}

/// 品种响应 (含关联产地)
#[derive(Debug, Serialize)]
pub struct MaterialResponse {
    pub id: i32,
    pub material_code: String,
    pub material_name: String,
    pub category_id: i32,
    pub description: Option<String>,
    pub status: i32,
    pub create_time: String,
    pub update_time: String,
    /// 关联的产地列表
    #[serde(default)]
    pub origins: Vec<crate::herb::herb_origin::model::OriginOptionResponse>,
}

impl From<crate::herb::herb_material::entity::Model> for MaterialResponse {
    fn from(m: crate::herb::herb_material::entity::Model) -> Self {
        Self {
            id: m.id,
            material_code: m.material_code,
            material_name: m.material_name,
            category_id: m.category_id,
            description: m.description,
            status: m.status,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
            origins: vec![],
        }
    }
}

/// 品种下拉选项
#[derive(Debug, Serialize)]
pub struct MaterialOptionResponse {
    pub id: i32,
    pub material_code: String,
    pub material_name: String,
    pub category_id: i32,
}

impl From<crate::herb::herb_material::entity::Model> for MaterialOptionResponse {
    fn from(m: crate::herb::herb_material::entity::Model) -> Self {
        Self {
            id: m.id,
            material_code: m.material_code,
            material_name: m.material_name,
            category_id: m.category_id,
        }
    }
}