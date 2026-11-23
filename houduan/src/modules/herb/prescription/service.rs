//! 处方调剂业务逻辑层
//!
//! 金额全部由后端按明细计算：`amount = dosage * unit_price`，
//! `total_amount = Σ amount`；客户端传入的金额字段一律不采信。

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{DatabaseConnection, TransactionTrait};

use crate::modules::herb::lookup;
use crate::modules::herb::prescription::entity::{prescription, prescription_item};
use crate::modules::herb::prescription::model::*;
use crate::modules::herb::prescription::repository::PrescriptionRepository;
use crate::shared::{is_unique_violation, money, order_code, validation, ApiError, PageResponse};

pub struct PrescriptionService;

impl PrescriptionService {
    /// 查询处方分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: PrescriptionQueryParams,
    ) -> Result<PageResponse<PrescriptionResponse>, ApiError> {
        if let Some(status) = params.status {
            validation::require_enum("处方状态", status, PRESCRIPTION_STATUSES)?;
        }

        let (headers, total) = PrescriptionRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.status,
        )
        .await?;

        let ids: Vec<i32> = headers.iter().map(|item| item.id).collect();
        let all_items = PrescriptionRepository::find_items_by_prescription_ids(db, &ids).await?;
        let material_ids: Vec<i32> = all_items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;

        let mut grouped_items: HashMap<i32, Vec<prescription_item::Model>> = HashMap::new();
        for item in all_items {
            grouped_items
                .entry(item.prescription_id)
                .or_default()
                .push(item);
        }

        let list = headers
            .into_iter()
            .map(|header| {
                let items = grouped_items.remove(&header.id).unwrap_or_default();
                Self::build_response(header, items, &names)
            })
            .collect();

        Ok(PageResponse::new(list, total, params.page_params()))
    }

    /// 查询处方详情（含明细）
    pub async fn get_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<PrescriptionResponse, ApiError> {
        let header = Self::find_header(db, id).await?;
        let items = PrescriptionRepository::find_items_by_prescription(db, id).await?;
        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        Ok(Self::build_response(header, items, &names))
    }

    /// 创建处方
    pub async fn create(
        db: &DatabaseConnection,
        data: CreatePrescriptionRequest,
    ) -> Result<PrescriptionResponse, ApiError> {
        Self::validate_create(&data)?;
        Self::verify_materials(db, &data.items).await?;

        let now = Utc::now();
        let prescribed_at = match data
            .prescribed_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) => validation::parse_datetime("开方时间", value)?,
            None => now,
        };

        let (item_models, total_amount) = Self::build_item_models(&data.items, now, 0);
        let mut header = prescription::Model {
            id: 0,
            prescription_code: String::new(),
            patient_name: data.patient_name.trim().to_string(),
            patient_phone: validation::normalize_optional(data.patient_phone),
            doctor_name: validation::normalize_optional(data.doctor_name),
            pharmacist_name: validation::normalize_optional(data.pharmacist_name),
            status: 0,
            total_amount: money::round_money(total_amount),
            prescribed_at,
            completed_at: None,
            remarks: validation::normalize_optional(data.remarks),
            create_time: now,
            update_time: now,
        };

        let id = Self::insert_with_code_retry(db, &mut header, &item_models).await?;
        Self::get_by_id(db, id).await
    }

    /// 更新处方（仅待调剂 / 调剂中可修改）
    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        data: UpdatePrescriptionRequest,
    ) -> Result<PrescriptionResponse, ApiError> {
        let mut header = Self::find_header(db, id).await?;
        if header.status == 2 || header.status == 3 {
            return Err(ApiError::BadRequest(
                "已完成或已取消的处方不能修改".to_string(),
            ));
        }

        if let Some(name) = data.patient_name.as_deref() {
            validation::require_text("患者姓名", name, 50)?;
        }
        validation::optional_max_len("患者电话", data.patient_phone.as_deref(), 20)?;
        validation::optional_max_len("开方医生", data.doctor_name.as_deref(), 50)?;
        validation::optional_max_len("调剂药师", data.pharmacist_name.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;

        let prescribed_at = match data
            .prescribed_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            Some(value) => Some(validation::parse_datetime("开方时间", value)?),
            None => None,
        };

        let now = Utc::now();
        let item_models = match data.items.as_ref() {
            Some(items) => {
                Self::validate_items(items)?;
                Self::verify_materials(db, items).await?;
                let (models, total_amount) = Self::build_item_models(items, now, id);
                header.total_amount = money::round_money(total_amount);
                Some(models)
            }
            None => None,
        };

        if let Some(name) = data.patient_name {
            header.patient_name = name.trim().to_string();
        }
        if data.patient_phone.is_some() {
            header.patient_phone = validation::normalize_optional(data.patient_phone);
        }
        if data.doctor_name.is_some() {
            header.doctor_name = validation::normalize_optional(data.doctor_name);
        }
        if data.pharmacist_name.is_some() {
            header.pharmacist_name = validation::normalize_optional(data.pharmacist_name);
        }
        if let Some(value) = prescribed_at {
            header.prescribed_at = value;
        }
        if data.remarks.is_some() {
            header.remarks = validation::normalize_optional(data.remarks);
        }
        header.update_time = now;

        let txn = db.begin().await?;
        PrescriptionRepository::update_header(&txn, &header).await?;
        if let Some(models) = item_models {
            PrescriptionRepository::delete_items_by_prescription(&txn, id).await?;
            for model in models {
                PrescriptionRepository::insert_item(&txn, &model).await?;
            }
        }
        txn.commit().await?;

        Self::get_by_id(db, id).await
    }

    /// 删除处方（已完成的处方不可删除）
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let header = Self::find_header(db, id).await?;
        if header.status == 2 {
            return Err(ApiError::BadRequest("已完成的处方不能删除".to_string()));
        }

        let txn = db.begin().await?;
        PrescriptionRepository::delete_items_by_prescription(&txn, id).await?;
        PrescriptionRepository::delete_header(&txn, id).await?;
        txn.commit().await?;
        Ok(())
    }

    /// 更新处方状态
    ///
    /// 允许的流转：`0 -> 1`（分配药师）、`1 -> 2`（完成）、`0/1 -> 3`（取消）；
    /// 其他流转一律拒绝。完成状态只改状态与时间，不扣减库存。
    pub async fn update_status(
        db: &DatabaseConnection,
        id: i32,
        data: UpdatePrescriptionStatusRequest,
    ) -> Result<PrescriptionResponse, ApiError> {
        validation::require_enum("处方状态", data.status, PRESCRIPTION_STATUSES)?;

        let mut header = Self::find_header(db, id).await?;
        let current = header.status;
        let now = Utc::now();

        match (current, data.status) {
            (0, 1) => {
                header.pharmacist_name = validation::normalize_optional(data.pharmacist_name);
            }
            (1, 2) => {
                header.completed_at = Some(now);
            }
            (0, 3) | (1, 3) => {}
            _ => {
                return Err(ApiError::BadRequest(format!(
                    "不允许从{}流转到{}",
                    status_text(current),
                    status_text(data.status)
                )))
            }
        }

        header.status = data.status;
        header.update_time = now;

        let txn = db.begin().await?;
        PrescriptionRepository::update_header(&txn, &header).await?;
        txn.commit().await?;

        Self::get_by_id(db, id).await
    }

    /// 按 ID 查询主表，统一“不存在”错误文案
    async fn find_header(db: &DatabaseConnection, id: i32) -> Result<prescription::Model, ApiError> {
        PrescriptionRepository::find_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("处方不存在".to_string()))
    }

    /// 新建请求校验
    fn validate_create(data: &CreatePrescriptionRequest) -> Result<(), ApiError> {
        validation::require_text("患者姓名", &data.patient_name, 50)?;
        validation::optional_max_len("患者电话", data.patient_phone.as_deref(), 20)?;
        validation::optional_max_len("开方医生", data.doctor_name.as_deref(), 50)?;
        validation::optional_max_len("调剂药师", data.pharmacist_name.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        Self::validate_items(&data.items)
    }

    /// 明细校验：药味数、药材 ID、剂量、单价、单位及重复项
    fn validate_items(items: &[PrescriptionItemRequest]) -> Result<(), ApiError> {
        if items.is_empty() {
            return Err(ApiError::BadRequest("处方明细不能为空".to_string()));
        }
        if items.len() > 50 {
            return Err(ApiError::BadRequest("单张处方最多 50 味药材".to_string()));
        }

        let mut seen = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let row = index + 1;
            validation::require_positive_id(&format!("第 {} 行药材 ID", row), item.material_id)?;
            validation::require_text(&format!("第 {} 行单位", row), &item.unit, 20)?;
            validation::require_positive(&format!("第 {} 行剂量", row), item.dosage)?;
            validation::require_max_decimal(
                &format!("第 {} 行剂量", row),
                item.dosage,
                money::max_quantity(),
            )?;
            validation::require_non_negative(&format!("第 {} 行单价", row), item.unit_price)?;
            validation::require_max_decimal(
                &format!("第 {} 行单价", row),
                item.unit_price,
                money::max_unit_price(),
            )?;
            validation::optional_max_len(
                &format!("第 {} 行用法", row),
                item.usage_text.as_deref(),
                200,
            )?;

            if !seen.insert(item.material_id) {
                return Err(ApiError::BadRequest(format!(
                    "第 {} 行药材重复，同一处方不能重复开同一味药",
                    row
                )));
            }
        }
        Ok(())
    }

    /// 校验明细引用的药材都存在（逻辑外键的应用层保障）
    async fn verify_materials(
        db: &DatabaseConnection,
        items: &[PrescriptionItemRequest],
    ) -> Result<(), ApiError> {
        let ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &ids).await?;
        if let Some(missing) = ids.into_iter().find(|id| !names.contains_key(id)) {
            return Err(ApiError::BadRequest(format!(
                "药材 ID {} 不存在",
                missing
            )));
        }
        Ok(())
    }

    /// 按后端规则计算明细金额与处方总价
    fn build_item_models(
        items: &[PrescriptionItemRequest],
        now: chrono::DateTime<Utc>,
        prescription_id: i32,
    ) -> (Vec<prescription_item::Model>, Decimal) {
        let mut total = Decimal::ZERO;
        let models = items
            .iter()
            .map(|item| {
                let amount = money::line_total(item.dosage, item.unit_price);
                total += amount;
                prescription_item::Model {
                    id: 0,
                    prescription_id,
                    material_id: item.material_id,
                    dosage: money::round_quantity(item.dosage),
                    unit: item.unit.trim().to_string(),
                    unit_price: money::round_unit_price(item.unit_price),
                    amount,
                    usage_text: validation::normalize_optional(item.usage_text.clone()),
                    create_time: now,
                    update_time: now,
                }
            })
            .collect();
        (models, total)
    }

    /// 处方号唯一冲突时重试
    async fn insert_with_code_retry(
        db: &DatabaseConnection,
        header: &mut prescription::Model,
        items: &[prescription_item::Model],
    ) -> Result<i32, ApiError> {
        for attempt in 1..=order_code::MAX_ATTEMPTS {
            header.prescription_code = order_code::generate("RX");
            let txn = db.begin().await?;

            match PrescriptionRepository::insert_header(&txn, header).await {
                Ok(id) => {
                    for item in items {
                        let mut model = item.clone();
                        model.prescription_id = id;
                        if let Err(e) = PrescriptionRepository::insert_item(&txn, &model).await {
                            tracing::error!("创建处方明细失败: {:?}", e);
                            return Err(ApiError::from(e));
                        }
                    }
                    txn.commit().await?;
                    return Ok(id);
                }
                Err(e) if is_unique_violation(&e) && attempt < order_code::MAX_ATTEMPTS => {
                    tracing::warn!(attempt, error = %e, "处方编号冲突，重新生成");
                    txn.rollback().await?;
                }
                Err(e) => {
                    tracing::error!("创建处方失败: {:?}", e);
                    return Err(ApiError::from(e));
                }
            }
        }

        Err(ApiError::Internal("生成处方编号失败，请重试".to_string()))
    }

    /// 组装处方响应
    fn build_response(
        header: prescription::Model,
        items: Vec<prescription_item::Model>,
        material_names: &HashMap<i32, String>,
    ) -> PrescriptionResponse {
        let item_count = items.len();
        let items = items
            .into_iter()
            .map(|item| PrescriptionItemResponse {
                id: item.id,
                prescription_id: item.prescription_id,
                material_id: item.material_id,
                material_name: material_names
                    .get(&item.material_id)
                    .cloned()
                    .unwrap_or_else(|| format!("药材#{}", item.material_id)),
                dosage: item.dosage,
                unit: item.unit,
                unit_price: item.unit_price,
                amount: item.amount,
                usage_text: item.usage_text,
                create_time: item.create_time.to_rfc3339(),
                update_time: item.update_time.to_rfc3339(),
            })
            .collect();

        PrescriptionResponse {
            id: header.id,
            prescription_code: header.prescription_code,
            patient_name: header.patient_name,
            patient_phone: header.patient_phone,
            doctor_name: header.doctor_name,
            pharmacist_name: header.pharmacist_name,
            status: header.status,
            status_text: status_text(header.status).to_string(),
            total_amount: header.total_amount,
            item_count,
            prescribed_at: header.prescribed_at.format("%Y-%m-%d %H:%M:%S").to_string(),
            completed_at: header
                .completed_at
                .map(|date| date.format("%Y-%m-%d %H:%M:%S").to_string()),
            remarks: header.remarks,
            create_time: header.create_time.to_rfc3339(),
            update_time: header.update_time.to_rfc3339(),
            items,
        }
    }
}
