//! 分类 DTO

use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建分类请求
#[derive(Debug, Deserialize)]
pub struct CreateCategoryRequest {
    /// 分类编码（唯一）
    pub category_code: String,
    /// 分类名称
    pub category_name: String,
    /// 父分类 ID (0=顶级)
    #[serde(default)]
    pub parent_id: i32,
    /// 排序号
    #[serde(default)]
    pub sort: i32,
    /// 状态 (0=启用, 1=停用)
    #[serde(default)]
    pub status: i32,
    /// 描述
    pub description: Option<String>,
}

/// 更新分类请求
#[derive(Debug, Deserialize)]
pub struct UpdateCategoryRequest {
    pub category_name: Option<String>,
    pub parent_id: Option<i32>,
    pub sort: Option<i32>,
    pub status: Option<i32>,
    pub description: Option<String>,
}

/// 分类查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct CategoryQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 父分类 ID (查询子分类)
    pub parent_id: Option<i32>,
    /// 状态筛选
    pub status: Option<i32>,
    /// 关键词搜索
    pub keyword: Option<String>,
}

impl CategoryQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 树形节点响应
#[derive(Debug, Serialize)]
pub struct CategoryTreeNode {
    pub id: i32,
    pub category_code: String,
    pub category_name: String,
    pub parent_id: i32,
    pub sort: i32,
    pub status: i32,
    pub description: Option<String>,
    pub create_time: String,
    pub update_time: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<CategoryTreeNode>,
}

/// 分类扁平响应
#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: i32,
    pub category_code: String,
    pub category_name: String,
    pub parent_id: i32,
    pub sort: i32,
    pub status: i32,
    pub description: Option<String>,
    pub create_time: String,
    pub update_time: String,
    /// 子分类数量
    pub children_count: i64,
}

impl From<crate::modules::herb::category::entity::Model> for CategoryResponse {
    fn from(m: crate::modules::herb::category::entity::Model) -> Self {
        Self {
            id: m.id,
            category_code: m.category_code,
            category_name: m.category_name,
            parent_id: m.parent_id,
            sort: m.sort,
            status: m.status,
            description: m.description,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
            children_count: 0,
        }
    }
}

/// 分类下拉选项
#[derive(Debug, Serialize)]
pub struct CategoryOptionResponse {
    pub id: i32,
    pub category_code: String,
    pub category_name: String,
    pub parent_id: i32,
}

impl From<crate::modules::herb::category::entity::Model> for CategoryOptionResponse {
    fn from(m: crate::modules::herb::category::entity::Model) -> Self {
        Self {
            id: m.id,
            category_code: m.category_code,
            category_name: m.category_name,
            parent_id: m.parent_id,
        }
    }
}