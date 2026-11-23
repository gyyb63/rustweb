//! 熬药记录业务逻辑层
//!
//! 创建时从药方复制明细快照，按份数计算总剂量，不扣库存；
//! 确认时在事务内按“有效期最早 -> 入库日期最早”分配批次，
//! 按单位换算后扣减库存，并写入逐批次扣库明细。

use std::collections::HashMap;

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{DatabaseConnection, TransactionTrait};

use crate::modules::herb::decoction::entity::{
    herb_decoction, herb_decoction_deduction, herb_decoction_item,
};
use crate::modules::herb::decoction::model::*;
use crate::modules::herb::decoction::repository::DecoctionRepository;
use crate::modules::herb::formula::repository::FormulaRepository;
use crate::modules::herb::lookup;
use crate::modules::herb::unit_conversion::converter::ConversionTable;
use crate::shared::{is_unique_violation, money, order_code, validation, ApiError, PageResponse};

/// 单张熬药记录的份数上限
const MAX_PORTIONS: i32 = 10000;
/// 煎煮次数 / 包装份数上限
const MAX_COUNT: i32 = 1000;

pub struct DecoctionService;

impl DecoctionService {
    /// 分页查询熬药记录
    pub async fn list(
        db: &DatabaseConnection,
        params: DecoctionQueryParams,
    ) -> Result<PageResponse<DecoctionResponse>, ApiError> {
        if let Some(status) = params.status {
            validation::require_enum("熬药状态", status, DECOCTION_STATUSES)?;
        }

        let (headers, total) = DecoctionRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.status,
            params.formula_id,
        )
        .await?;

        let ids: Vec<i32> = headers.iter().map(|item| item.id).collect();
        let all_items = DecoctionRepository::find_items_by_decoction_ids(db, &ids).await?;
        let all_deductions =
            DecoctionRepository::find_deductions_by_decoction_ids(db, &ids).await?;

        let mut material_ids: Vec<i32> = all_items.iter().map(|item| item.material_id).collect();
        material_ids.extend(all_deductions.iter().map(|item| item.material_id));
        let names = lookup::material_name_map(db, &material_ids).await?;

        let mut grouped_items: HashMap<i32, Vec<herb_decoction_item::Model>> = HashMap::new();
        for item in all_items {
            grouped_items
                .entry(item.decoction_id)
                .or_default()
                .push(item);
        }
        let mut grouped_deductions: HashMap<i32, Vec<herb_decoction_deduction::Model>> =
            HashMap::new();
        for deduction in all_deductions {
            grouped_deductions
                .entry(deduction.decoction_id)
                .or_default()
                .push(deduction);
        }

        let list = headers
            .into_iter()
            .map(|header| {
                let items = grouped_items.remove(&header.id).unwrap_or_default();
                let deductions = grouped_deductions.remove(&header.id).unwrap_or_default();
                Self::build_response(header, items, deductions, &names)
            })
            .collect();

        Ok(PageResponse::new(list, total, params.page_params()))
    }

    /// 查询熬药详情（含明细快照与扣库明细）
    pub async fn get_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<DecoctionResponse, ApiError> {
        let header = Self::find_header(db, id).await?;
        let items = DecoctionRepository::find_items_by_decoction(db, id).await?;
        let deductions = DecoctionRepository::find_deductions_by_decoction(db, id).await?;

        let mut material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        material_ids.extend(deductions.iter().map(|item| item.material_id));
        let names = lookup::material_name_map(db, &material_ids).await?;

        Ok(Self::build_response(header, items, deductions, &names))
    }

    /// 创建熬药记录：必须选药方，从药方复制明细快照，不扣库存
    pub async fn create(
        db: &DatabaseConnection,
        data: CreateDecoctionRequest,
    ) -> Result<DecoctionResponse, ApiError> {
        Self::validate_portions("熬药份数", data.portions)?;
        Self::validate_count("煎煮次数", data.decoction_times)?;
        Self::validate_count("包装份数", data.package_count)?;
        validation::require_positive_id("药方 ID", data.formula_id)?;
        validation::optional_max_len("操作人", data.operator.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        Self::validate_amount("加水量", data.water_amount)?;
        Self::validate_amount("取汁量", data.yield_amount)?;

        let formula = FormulaRepository::find_by_id(db, data.formula_id)
            .await?
            .ok_or_else(|| ApiError::NotFound("药方不存在".to_string()))?;
        if formula.status != 0 {
            return Err(ApiError::BadRequest("已停用的药方不能用于熬药".to_string()));
        }

        let formula_items = FormulaRepository::find_items_by_formula(db, data.formula_id).await?;
        if formula_items.is_empty() {
            return Err(ApiError::BadRequest(
                "该药方没有药材明细，不能用于熬药".to_string(),
            ));
        }

        let material_ids: Vec<i32> = formula_items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;

        let now = Utc::now();
        let item_models: Vec<herb_decoction_item::Model> = formula_items
            .iter()
            .map(|item| herb_decoction_item::Model {
                id: 0,
                decoction_id: 0,
                material_id: item.material_id,
                material_name: names.get(&item.material_id).cloned(),
                dosage_per_portion: item.dosage,
                total_dosage: money::round_quantity(item.dosage * Decimal::from(data.portions)),
                unit: item.unit.clone(),
                usage_text: item.usage_text.clone(),
                sort_no: item.sort_no,
                create_time: now,
                update_time: now,
            })
            .collect();

        let mut header = herb_decoction::Model {
            id: 0,
            decoction_code: String::new(),
            formula_id: formula.id,
            formula_name: formula.formula_name,
            portions: data.portions,
            operator: validation::normalize_optional(data.operator),
            decoction_times: data.decoction_times,
            water_amount: data.water_amount.map(money::round_quantity),
            yield_amount: data.yield_amount.map(money::round_quantity),
            package_count: data.package_count,
            status: 0,
            confirm_time: None,
            remarks: validation::normalize_optional(data.remarks),
            create_time: now,
            update_time: now,
        };

        let id = Self::insert_with_code_retry(db, &mut header, &item_models).await?;
        Self::get_by_id(db, id).await
    }

    /// 更新待确认的熬药记录
    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        data: UpdateDecoctionRequest,
    ) -> Result<DecoctionResponse, ApiError> {
        let mut header = Self::find_header(db, id).await?;
        Self::require_pending(&header, "修改")?;

        if let Some(portions) = data.portions {
            Self::validate_portions("熬药份数", portions)?;
        }
        if let Some(times) = data.decoction_times {
            Self::validate_count("煎煮次数", times)?;
        }
        if let Some(count) = data.package_count {
            Self::validate_count("包装份数", count)?;
        }
        validation::optional_max_len("操作人", data.operator.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        if data.water_amount.is_some() {
            Self::validate_amount("加水量", data.water_amount)?;
        }
        if data.yield_amount.is_some() {
            Self::validate_amount("取汁量", data.yield_amount)?;
        }

        let portions_changed = data.portions.is_some() && data.portions != Some(header.portions);
        let now = Utc::now();

        if let Some(portions) = data.portions {
            header.portions = portions;
        }
        if let Some(times) = data.decoction_times {
            header.decoction_times = times;
        }
        if let Some(count) = data.package_count {
            header.package_count = count;
        }
        if data.operator.is_some() {
            header.operator = validation::normalize_optional(data.operator);
        }
        if data.water_amount.is_some() {
            header.water_amount = data.water_amount.map(money::round_quantity);
        }
        if data.yield_amount.is_some() {
            header.yield_amount = data.yield_amount.map(money::round_quantity);
        }
        if data.remarks.is_some() {
            header.remarks = validation::normalize_optional(data.remarks);
        }
        header.update_time = now;

        let txn = db.begin().await?;
        DecoctionRepository::update_header(&txn, &header).await?;
        if portions_changed {
            // 待确认记录尚无扣库明细，可安全按新份数重算快照总剂量。
            let items = DecoctionRepository::find_items_by_decoction(&txn, id).await?;
            for mut item in items {
                item.total_dosage =
                    money::round_quantity(item.dosage_per_portion * Decimal::from(header.portions));
                item.update_time = now;
                DecoctionRepository::update_item(&txn, &item).await?;
            }
        }
        txn.commit().await?;

        Self::get_by_id(db, id).await
    }

    /// 删除熬药记录（仅待确认 / 已取消，已确认只读）
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let header = Self::find_header(db, id).await?;
        if header.status == 1 {
            return Err(ApiError::BadRequest("已确认的熬药记录不能删除".to_string()));
        }

        let txn = db.begin().await?;
        DecoctionRepository::delete_deductions_by_decoction(&txn, id).await?;
        DecoctionRepository::delete_items_by_decoction(&txn, id).await?;
        DecoctionRepository::delete_header(&txn, id).await?;
        txn.commit().await?;
        Ok(())
    }

    /// 取消待确认的熬药记录（未扣库）
    pub async fn cancel(db: &DatabaseConnection, id: i32) -> Result<DecoctionResponse, ApiError> {
        let mut header = Self::find_header(db, id).await?;
        Self::require_pending(&header, "取消")?;

        header.status = 2;
        header.update_time = Utc::now();
        DecoctionRepository::update_header(db, &header).await?;
        Self::get_by_id(db, id).await
    }

    /// 确认熬药：事务内扣减库存，重复确认返回 400
    pub async fn confirm(db: &DatabaseConnection, id: i32) -> Result<DecoctionResponse, ApiError> {
        let mut header = Self::find_header(db, id).await?;
        Self::require_pending(&header, "确认")?;

        let items = DecoctionRepository::find_items_by_decoction(db, id).await?;
        if items.is_empty() {
            return Err(ApiError::BadRequest("熬药明细为空，不能确认".to_string()));
        }

        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        let table = ConversionTable::load(db, &material_ids).await?;
        let now = Utc::now();

        let txn = db.begin().await?;
        let result =
            Self::deduct_in_transaction(&txn, &mut header, &items, &names, &table, now).await;

        match result {
            Ok(()) => txn.commit().await?,
            Err(err) => {
                txn.rollback().await?;
                return Err(err);
            }
        }

        Self::get_by_id(db, id).await
    }

    /// 事务内逐明细、逐批次扣库
    async fn deduct_in_transaction(
        txn: &sea_orm::DatabaseTransaction,
        header: &mut herb_decoction::Model,
        items: &[herb_decoction_item::Model],
        names: &HashMap<i32, String>,
        table: &ConversionTable,
        now: chrono::DateTime<Utc>,
    ) -> Result<(), ApiError> {
        for item in items {
            let material_name = names
                .get(&item.material_id)
                .cloned()
                .unwrap_or_else(|| format!("药材#{}", item.material_id));
            let mut remaining = item.total_dosage;

            // FOR UPDATE 锁定该药材所有可用批次，防止并发超扣。
            let batches =
                DecoctionRepository::find_available_batches(txn, item.material_id).await?;
            if batches.is_empty() {
                return Err(ApiError::BadRequest(format!(
                    "【{}】没有可用库存批次",
                    material_name
                )));
            }

            for mut batch in batches {
                if remaining <= Decimal::ZERO {
                    break;
                }
                let available = money::round_quantity(batch.available_quantity);
                if available <= Decimal::ZERO {
                    continue;
                }

                let factor = table
                    .factor(&item.unit, &batch.unit, item.material_id)
                    .map_err(|_| {
                        ApiError::BadRequest(format!(
                            "【{}】缺少从 {} 到 {} 的单位换算规则",
                            material_name, item.unit, batch.unit
                        ))
                    })?;
                if factor <= Decimal::ZERO {
                    return Err(ApiError::BadRequest(format!(
                        "【{}】的换算系数必须大于 0",
                        material_name
                    )));
                }

                let need_in_batch = remaining * factor;
                let (deduct_qty, new_remaining) = if available >= need_in_batch {
                    (money::round_quantity(need_in_batch), Decimal::ZERO)
                } else {
                    (available, remaining - available / factor)
                };

                if deduct_qty <= Decimal::ZERO {
                    return Err(ApiError::BadRequest(format!(
                        "【{}】换算后的扣除数量小于库存精度，无法扣减",
                        material_name
                    )));
                }

                batch.quantity -= deduct_qty;
                batch.available_quantity -= deduct_qty;
                batch.update_time = now;
                DecoctionRepository::deduct_inventory(txn, &batch).await?;

                DecoctionRepository::insert_deduction(
                    txn,
                    &herb_decoction_deduction::Model {
                        id: 0,
                        decoction_id: header.id,
                        decoction_item_id: item.id,
                        material_id: item.material_id,
                        inventory_id: batch.id,
                        batch_no: batch.batch_no.clone(),
                        quantity: deduct_qty,
                        unit: batch.unit.clone(),
                        create_time: now,
                    },
                )
                .await?;

                remaining = new_remaining;
            }

            if remaining > Decimal::ZERO {
                return Err(ApiError::BadRequest(format!(
                    "【{}】库存不足，尚缺 {} {}",
                    material_name, remaining, item.unit
                )));
            }
        }

        header.status = 1;
        header.confirm_time = Some(now);
        header.update_time = now;
        DecoctionRepository::update_header(txn, header).await?;
        Ok(())
    }

    /// 按 ID 查询熬药主表，统一“不存在”错误文案
    async fn find_header(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<herb_decoction::Model, ApiError> {
        DecoctionRepository::find_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("熬药记录不存在".to_string()))
    }

    /// 要求记录处于待确认状态
    fn require_pending(header: &herb_decoction::Model, action: &str) -> Result<(), ApiError> {
        if header.status != 0 {
            return Err(ApiError::BadRequest(format!(
                "只有待确认的熬药记录才能{}",
                action
            )));
        }
        Ok(())
    }

    /// 校验份数
    fn validate_portions(field: &str, value: i32) -> Result<(), ApiError> {
        if value <= 0 || value > MAX_PORTIONS {
            return Err(ApiError::BadRequest(format!(
                "{}必须介于 1 和 {} 之间",
                field, MAX_PORTIONS
            )));
        }
        Ok(())
    }

    /// 校验次数类字段
    fn validate_count(field: &str, value: i32) -> Result<(), ApiError> {
        if value <= 0 || value > MAX_COUNT {
            return Err(ApiError::BadRequest(format!(
                "{}必须介于 1 和 {} 之间",
                field, MAX_COUNT
            )));
        }
        Ok(())
    }

    /// 校验容量类字段
    fn validate_amount(field: &str, value: Option<Decimal>) -> Result<(), ApiError> {
        if let Some(value) = value {
            validation::require_non_negative(field, value)?;
            validation::require_max_decimal(field, value, money::max_quantity())?;
        }
        Ok(())
    }

    /// 熬药编号唯一冲突时重试
    async fn insert_with_code_retry(
        db: &DatabaseConnection,
        header: &mut herb_decoction::Model,
        items: &[herb_decoction_item::Model],
    ) -> Result<i32, ApiError> {
        for attempt in 1..=order_code::MAX_ATTEMPTS {
            header.decoction_code = order_code::generate("DY");
            let txn = db.begin().await?;

            match DecoctionRepository::insert_header(&txn, header).await {
                Ok(id) => {
                    for item in items {
                        let mut model = item.clone();
                        model.decoction_id = id;
                        if let Err(e) = DecoctionRepository::insert_item(&txn, &model).await {
                            tracing::error!("创建熬药明细失败: {:?}", e);
                            return Err(ApiError::from(e));
                        }
                    }
                    txn.commit().await?;
                    return Ok(id);
                }
                Err(e) if is_unique_violation(&e) && attempt < order_code::MAX_ATTEMPTS => {
                    tracing::warn!(attempt, error = %e, "熬药编号冲突，重新生成");
                    txn.rollback().await?;
                }
                Err(e) => {
                    tracing::error!("创建熬药记录失败: {:?}", e);
                    return Err(ApiError::from(e));
                }
            }
        }

        Err(ApiError::Internal("生成熬药编号失败，请重试".to_string()))
    }

    /// 组装熬药响应
    fn build_response(
        header: herb_decoction::Model,
        items: Vec<herb_decoction_item::Model>,
        deductions: Vec<herb_decoction_deduction::Model>,
        names: &HashMap<i32, String>,
    ) -> DecoctionResponse {
        let items = items
            .into_iter()
            .map(|item| DecoctionItemResponse {
                id: item.id,
                decoction_id: item.decoction_id,
                material_id: item.material_id,
                material_name: item.material_name.clone().unwrap_or_else(|| {
                    names
                        .get(&item.material_id)
                        .cloned()
                        .unwrap_or_else(|| format!("药材#{}", item.material_id))
                }),
                dosage_per_portion: item.dosage_per_portion,
                total_dosage: item.total_dosage,
                unit: item.unit,
                usage_text: item.usage_text,
                sort_no: item.sort_no,
                create_time: item.create_time.to_rfc3339(),
                update_time: item.update_time.to_rfc3339(),
            })
            .collect();

        let deductions = deductions
            .into_iter()
            .map(|item| DecoctionDeductionResponse {
                id: item.id,
                decoction_id: item.decoction_id,
                decoction_item_id: item.decoction_item_id,
                material_id: item.material_id,
                material_name: names
                    .get(&item.material_id)
                    .cloned()
                    .unwrap_or_else(|| format!("药材#{}", item.material_id)),
                inventory_id: item.inventory_id,
                batch_no: item.batch_no,
                quantity: item.quantity,
                unit: item.unit,
                create_time: item.create_time.to_rfc3339(),
            })
            .collect();

        DecoctionResponse {
            id: header.id,
            decoction_code: header.decoction_code,
            formula_id: header.formula_id,
            formula_name: header.formula_name,
            portions: header.portions,
            operator: header.operator,
            decoction_times: header.decoction_times,
            water_amount: header.water_amount,
            yield_amount: header.yield_amount,
            package_count: header.package_count,
            status: header.status,
            status_text: status_text(header.status).to_string(),
            confirm_time: header
                .confirm_time
                .map(|date| date.format("%Y-%m-%d %H:%M:%S").to_string()),
            remarks: header.remarks,
            create_time: header.create_time.to_rfc3339(),
            update_time: header.update_time.to_rfc3339(),
            items,
            deductions,
        }
    }
}
