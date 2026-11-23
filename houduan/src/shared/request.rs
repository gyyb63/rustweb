//! 通用请求参数类型

use serde::Deserialize;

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
