//! 处方调剂 DTO

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::shared::pagination::{default_page, default_page_size, PageParams};

/// 处方状态允许值：0=待调剂, 1=调剂中, 2=已完成, 3=已取消
pub const PRESCRIPTION_STATUSES: &[i32] = &[0, 1, 2, 3];

/// 明细默认单位
fn default_unit() -> String {
    "g".to_string()
}

/// 处方明细请求（新建 / 更新共用）
#[derive(Debug, Clone, Deserialize)]
pub struct PrescriptionItemRequest {
    /// 药材 ID（逻辑外键 -> herb_material.id）
    pub material_id: i32,
    /// 剂量
    pub dosage: Decimal,
    /// 单位（默认 g）
    #[serde(default = "default_unit")]
    pub unit: String,
    /// 单价
    pub unit_price: Decimal,
    /// 用法（先煎/后下/另煎等）
    pub usage_text: Option<String>,
}

/// 创建处方请求
#[derive(Debug, Deserialize)]
pub struct CreatePrescriptionRequest {
    /// 患者姓名
    pub patient_name: String,
    /// 患者电话
    pub patient_phone: Option<String>,
    /// 开方医生
    pub doctor_name: Option<String>,
    /// 调剂药师（NULL=待分配）
    pub pharmacist_name: Option<String>,
    /// 开方时间；缺省取服务器当前时间
    pub prescribed_at: Option<String>,
    /// 备注
    pub remarks: Option<String>,
    /// 处方明细（至少一味）
    pub items: Vec<PrescriptionItemRequest>,
}

/// 更新处方请求
///
/// 与创建请求一致使用全量字段，`items` 为 `None` 时表示不改动明细。
#[derive(Debug, Deserialize)]
pub struct UpdatePrescriptionRequest {
    pub patient_name: Option<String>,
    pub patient_phone: Option<String>,
    pub doctor_name: Option<String>,
    pub pharmacist_name: Option<String>,
    pub prescribed_at: Option<String>,
    pub remarks: Option<String>,
    pub items: Option<Vec<PrescriptionItemRequest>>,
}

/// 处方状态更新请求
#[derive(Debug, Deserialize)]
pub struct UpdatePrescriptionStatusRequest {
    /// 目标状态：0=待调剂, 1=调剂中, 2=已完成, 3=已取消
    pub status: i32,
    /// 调剂药师；`0 -> 1` 时可用于分配药师
    pub pharmacist_name: Option<String>,
}

/// 处方查询参数
///
/// 分页字段直接平铺，避免 `#[serde(flatten)]`（axum Query 不支持）。
#[derive(Debug, Deserialize)]
pub struct PrescriptionQueryParams {
    /// 页码 (从 1 开始)
    #[serde(default = "default_page")]
    pub page: u64,
    /// 每页条数
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    /// 处方编号 / 患者姓名模糊搜索
    pub keyword: Option<String>,
    /// 状态筛选
    pub status: Option<i32>,
}

impl PrescriptionQueryParams {
    /// 转换为通用分页参数
    pub fn page_params(&self) -> PageParams {
        PageParams {
            page: self.page,
            page_size: self.page_size,
        }
    }
}

/// 处方明细响应
#[derive(Debug, Serialize)]
pub struct PrescriptionItemResponse {
    pub id: i32,
    pub prescription_id: i32,
    pub material_id: i32,
    /// 药材名称（service 层回填）
    pub material_name: String,
    pub dosage: Decimal,
    pub unit: String,
    pub unit_price: Decimal,
    /// 小计金额 = 剂量 × 单价（后端计算）
    pub amount: Decimal,
    pub usage_text: Option<String>,
    pub create_time: String,
    pub update_time: String,
}

/// 处方响应（列表与详情共用）
#[derive(Debug, Serialize)]
pub struct PrescriptionResponse {
    pub id: i32,
    pub prescription_code: String,
    pub patient_name: String,
    pub patient_phone: Option<String>,
    pub doctor_name: Option<String>,
    pub pharmacist_name: Option<String>,
    /// 状态：0=待调剂, 1=调剂中, 2=已完成, 3=已取消
    pub status: i32,
    /// 状态中文名
    pub status_text: String,
    /// 处方总金额（明细汇总）
    pub total_amount: Decimal,
    /// 药味数
    pub item_count: usize,
    pub prescribed_at: String,
    pub completed_at: Option<String>,
    pub remarks: Option<String>,
    pub create_time: String,
    pub update_time: String,
    /// 处方明细
    pub items: Vec<PrescriptionItemResponse>,
}

/// 状态中文名
pub fn status_text(status: i32) -> &'static str {
    match status {
        0 => "待调剂",
        1 => "调剂中",
        2 => "已完成",
        3 => "已取消",
        _ => "未知状态",
    }
}
