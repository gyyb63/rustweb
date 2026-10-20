//! 药材模块共用类型、常量与工具

use serde::{Deserialize, Serialize};

/// 统一分页参数
#[derive(Debug, Deserialize, Clone, Copy)]
pub struct PageParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
}

fn default_page() -> u64 {
    1
}
fn default_page_size() -> u64 {
    20
}

impl PageParams {
    pub fn offset(&self) -> u64 {
        (self.page.saturating_sub(1)) * self.page_size
    }
    pub fn limit(&self) -> u64 {
        self.page_size.min(100)
    }
}

/// 统一分页响应
#[derive(Debug, Serialize)]
pub struct PageResponse<T> {
    pub list: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

impl<T> PageResponse<T> {
    pub fn new(list: Vec<T>, total: u64, params: PageParams) -> Self {
        Self {
            list,
            total,
            page: params.page,
            page_size: params.page_size,
        }
    }
}

/// 通用 ID 路径参数
#[derive(Debug, Deserialize)]
pub struct IdPath {
    pub id: i32,
}

/// 通用状态更新请求
#[derive(Debug, Deserialize)]
pub struct StatusUpdateRequest {
    pub status: i32, // 0=启用, 1=停用
}

/// 排序调整请求
#[derive(Debug, Deserialize)]
pub struct SortUpdateRequest {
    pub sort: i32,
}

/// 批量 ID 请求
#[derive(Debug, Deserialize)]
pub struct BatchIdsRequest {
    pub ids: Vec<i32>,
}