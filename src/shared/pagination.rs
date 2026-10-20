//! 分页参数与分页响应
//!
//! 分页参数直接平铺在查询 DTO 中，不使用 `#[serde(flatten)]`：
//! axum 的 `Query` 基于 `serde_urlencoded`，不支持 flatten。

use serde::{Deserialize, Serialize};

/// 默认页码（从 1 开始）
pub fn default_page() -> u64 {
    1
}

/// 默认每页条数
pub fn default_page_size() -> u64 {
    20
}

/// 统一分页参数
#[derive(Debug, Deserialize, Clone, Copy)]
pub struct PageParams {
    /// 页码 (从 1 开始)
    pub page: u64,
    /// 每页条数
    pub page_size: u64,
}

impl PageParams {
    /// 计算 SQL OFFSET
    pub fn offset(&self) -> u64 {
        (self.page.saturating_sub(1)) * self.page_size
    }

    /// 计算 SQL LIMIT（单页最多 100 条）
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
