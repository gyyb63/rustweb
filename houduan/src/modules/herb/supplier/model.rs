//! 供应商 DTO

use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建供应商请求
#[derive(Debug, Deserialize)]
pub struct CreateSupplierRequest {
    /// 供应商编码（唯一）
    pub supplier_code: String,
    /// 供应商名称
    pub supplier_name: String,
    /// 联系人
    pub contact_person: Option<String>,
    /// 联系电话
    pub phone: Option<String>,
    /// 地址
    pub address: Option<String>,
    /// 资质证书
    pub qualification: Option<String>,
    /// 供应商等级（0=普通,1=重点,2=战略）
    #[serde(default)]
    pub level: i32,
    /// 信用评分
    #[serde(default)]
    pub credit_score: i32,
    /// 状态（0=启用,1=停用）
    #[serde(default)]
    pub status: i32,
}

/// 更新供应商请求
#[derive(Debug, Deserialize)]
pub struct UpdateSupplierRequest {
    pub supplier_name: Option<String>,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub qualification: Option<String>,
    pub level: Option<i32>,
    pub credit_score: Option<i32>,
    pub status: Option<i32>,
}

/// 供应商查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct SupplierQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 名称模糊搜索
    pub keyword: Option<String>,
    /// 状态筛选
    pub status: Option<i32>,
}

impl SupplierQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 供应商响应
#[derive(Debug, Serialize)]
pub struct SupplierResponse {
    pub id: i32,
    pub supplier_code: String,
    pub supplier_name: String,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub qualification: Option<String>,
    pub level: i32,
    pub credit_score: i32,
    pub status: i32,
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::modules::herb::supplier::entity::Model> for SupplierResponse {
    fn from(m: crate::modules::herb::supplier::entity::Model) -> Self {
        Self {
            id: m.id,
            supplier_code: m.supplier_code,
            supplier_name: m.supplier_name,
            contact_person: m.contact_person,
            phone: m.phone,
            address: m.address,
            qualification: m.qualification,
            level: m.level,
            credit_score: m.credit_score,
            status: m.status,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 供应商下拉选项
#[derive(Debug, Serialize)]
pub struct SupplierOptionResponse {
    pub id: i32,
    pub supplier_code: String,
    pub supplier_name: String,
}

impl From<crate::modules::herb::supplier::entity::Model> for SupplierOptionResponse {
    fn from(m: crate::modules::herb::supplier::entity::Model) -> Self {
        Self {
            id: m.id,
            supplier_code: m.supplier_code,
            supplier_name: m.supplier_name,
        }
    }
}
