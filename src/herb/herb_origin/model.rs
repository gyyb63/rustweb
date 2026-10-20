//! 产地 DTO

use serde::{Deserialize, Serialize};
use crate::herb::common::PageParams;

/// 创建产地请求
#[derive(Debug, Deserialize)]
pub struct CreateOriginRequest {
    /// 产区编码（唯一）
    pub origin_code: String,
    /// 产区名称
    pub origin_name: String,
    /// 所属省份
    pub province: Option<String>,
    /// 地理位置
    pub location: Option<String>,
    /// 气候特征
    pub climate: Option<String>,
    /// 土壤条件
    pub soil: Option<String>,
    /// 描述
    pub description: Option<String>,
}

/// 更新产地请求
#[derive(Debug, Deserialize)]
pub struct UpdateOriginRequest {
    pub origin_name: Option<String>,
    pub province: Option<String>,
    pub location: Option<String>,
    pub climate: Option<String>,
    pub soil: Option<String>,
    pub description: Option<String>,
}

/// 产地查询参数
#[derive(Debug, Deserialize)]
pub struct OriginQueryParams {
    #[serde(flatten)]
    pub page: PageParams,
    /// 省份模糊搜索
    pub province: Option<String>,
    /// 关键词搜索 (名称/编码)
    pub keyword: Option<String>,
}

/// 产地响应
#[derive(Debug, Serialize)]
pub struct OriginResponse {
    pub id: i32,
    pub origin_code: String,
    pub origin_name: String,
    pub province: Option<String>,
    pub location: Option<String>,
    pub climate: Option<String>,
    pub soil: Option<String>,
    pub description: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::herb::herb_origin::entity::Model> for OriginResponse {
    fn from(m: crate::herb::herb_origin::entity::Model) -> Self {
        Self {
            id: m.id,
            origin_code: m.origin_code,
            origin_name: m.origin_name,
            province: m.province,
            location: m.location,
            climate: m.climate,
            soil: m.soil,
            description: m.description,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 产地下拉选项响应
#[derive(Debug, Serialize)]
pub struct OriginOptionResponse {
    pub id: i32,
    pub origin_code: String,
    pub origin_name: String,
}

impl From<crate::herb::herb_origin::entity::Model> for OriginOptionResponse {
    fn from(m: crate::herb::herb_origin::entity::Model) -> Self {
        Self {
            id: m.id,
            origin_code: m.origin_code,
            origin_name: m.origin_name,
        }
    }
}