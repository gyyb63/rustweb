//! 客户 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 创建客户请求
#[derive(Debug, Deserialize)]
pub struct CreateCustomerRequest {
    /// 客户编码（唯一）
    pub customer_code: String,
    /// 客户名称
    pub customer_name: String,
    /// 联系人
    pub contact_person: Option<String>,
    /// 联系电话
    pub phone: Option<String>,
    /// 地址
    pub address: Option<String>,
    /// 客户等级（0=普通,1=VIP,2=合作）
    #[serde(default)]
    pub level: i32,
    /// 信用额度
    #[serde(default)]
    pub credit_limit: Decimal,
    /// 状态（0=启用,1=停用）
    #[serde(default)]
    pub status: i32,
}

/// 更新客户请求
#[derive(Debug, Deserialize)]
pub struct UpdateCustomerRequest {
    pub customer_name: Option<String>,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub level: Option<i32>,
    pub credit_limit: Option<Decimal>,
    pub status: Option<i32>,
}

/// 客户查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct CustomerQueryParams {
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

impl CustomerQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 客户响应
#[derive(Debug, Serialize)]
pub struct CustomerResponse {
    pub id: i32,
    pub customer_code: String,
    pub customer_name: String,
    pub contact_person: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub level: i32,
    pub credit_limit: Decimal,
    pub status: i32,
    pub create_time: String,
    pub update_time: String,
}

impl From<crate::modules::herb::customer::entity::Model> for CustomerResponse {
    fn from(m: crate::modules::herb::customer::entity::Model) -> Self {
        Self {
            id: m.id,
            customer_code: m.customer_code,
            customer_name: m.customer_name,
            contact_person: m.contact_person,
            phone: m.phone,
            address: m.address,
            level: m.level,
            credit_limit: m.credit_limit,
            status: m.status,
            create_time: m.create_time.to_rfc3339(),
            update_time: m.update_time.to_rfc3339(),
        }
    }
}

/// 客户下拉选项
#[derive(Debug, Serialize)]
pub struct CustomerOptionResponse {
    pub id: i32,
    pub customer_code: String,
    pub customer_name: String,
}

impl From<crate::modules::herb::customer::entity::Model> for CustomerOptionResponse {
    fn from(m: crate::modules::herb::customer::entity::Model) -> Self {
        Self {
            id: m.id,
            customer_code: m.customer_code,
            customer_name: m.customer_name,
        }
    }
}
