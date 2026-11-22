//! 药方模板业务逻辑层
//!
//! 药方是可复用模板：创建时校验药材存在且单位可换算，熬药时按份数复制明细快照。

use std::collections::{HashMap, HashSet};

use chrono::Utc;
use sea_orm::{DatabaseConnection, TransactionTrait};

use crate::modules::herb::formula::entity::{herb_formula, herb_formula_item};
use crate::modules::herb::formula::model::*;
use crate::modules::herb::formula::repository::FormulaRepository;
use crate::modules::herb::lookup;
use crate::modules::herb::unit_conversion::converter::ConversionTable;
use crate::shared::{is_unique_violation, money, order_code, validation, ApiError, PageResponse};

pub struct FormulaService;

impl FormulaService {
    /// 分页查询药方
    pub async fn list(
        db: &DatabaseConnection,
        params: FormulaQueryParams,
    ) -> Result<PageResponse<FormulaResponse>, ApiError> {
        if let Some(status) = params.status {
            validation::require_enum("药方状态", status, FORMULA_STATUSES)?;
        }

        let (headers, total) = FormulaRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.status,
        )
        .await?;

        let ids: Vec<i32> = headers.iter().map(|item| item.id).collect();
        let all_items = FormulaRepository::find_items_by_formula_ids(db, &ids).await?;
        let material_ids: Vec<i32> = all_items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;

        let mut grouped: HashMap<i32, Vec<herb_formula_item::Model>> = HashMap::new();
        for item in all_items {
            grouped.entry(item.formula_id).or_default().push(item);
        }

        let list = headers
            .into_iter()
            .map(|header| {
                let items = grouped.remove(&header.id).unwrap_or_default();
                Self::build_response(header, items, &names)
            })
            .collect();

        Ok(PageResponse::new(list, total, params.page_params()))
    }

    /// 查询药方详情（含明细）
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<FormulaResponse, ApiError> {
        let header = Self::find_header(db, id).await?;
        let items = FormulaRepository::find_items_by_formula(db, id).await?;
        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        Ok(Self::build_response(header, items, &names))
    }

    /// 药方下拉选项（只返回启用药方）
    pub async fn options(db: &DatabaseConnection) -> Result<Vec<FormulaOption>, ApiError> {
        let headers = FormulaRepository::find_options(db).await?;
        let ids: Vec<i32> = headers.iter().map(|item| item.id).collect();
        let all_items = FormulaRepository::find_items_by_formula_ids(db, &ids).await?;

        let mut counts: HashMap<i32, usize> = HashMap::new();
        for item in all_items {
            *counts.entry(item.formula_id).or_default() += 1;
        }

        Ok(headers
            .into_iter()
            .map(|header| FormulaOption {
                id: header.id,
                formula_code: header.formula_code,
                formula_name: header.formula_name,
                item_count: *counts.get(&header.id).unwrap_or(&0),
            })
            .collect())
    }

    /// 创建药方
    pub async fn create(
        db: &DatabaseConnection,
        data: CreateFormulaRequest,
    ) -> Result<FormulaResponse, ApiError> {
        Self::validate_create(&data)?;
        Self::verify_items(db, &data.items).await?;

        let now = Utc::now();
        let item_models = Self::build_item_models(&data.items, now, 0);
        let mut header = herb_formula::Model {
            id: 0,
            formula_code: String::new(),
            formula_name: data.formula_name.trim().to_string(),
            alias: validation::normalize_optional(data.alias),
            efficacy: validation::normalize_optional(data.efficacy),
            usage_dosage: validation::normalize_optional(data.usage_dosage),
            contraindication: validation::normalize_optional(data.contraindication),
            remarks: validation::normalize_optional(data.remarks),
            status: data.status,
            create_time: now,
            update_time: now,
        };

        let id = Self::insert_with_code_retry(db, &mut header, &item_models).await?;
        Self::get_by_id(db, id).await
    }

    /// 更新药方
    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        data: UpdateFormulaRequest,
    ) -> Result<FormulaResponse, ApiError> {
        let mut header = Self::find_header(db, id).await?;

        if let Some(name) = data.formula_name.as_deref() {
            validation::require_text("药方名称", name, 50)?;
        }
        validation::optional_max_len("别名", data.alias.as_deref(), 100)?;
        validation::optional_max_len("功效", data.efficacy.as_deref(), 200)?;
        validation::optional_max_len("用法用量", data.usage_dosage.as_deref(), 200)?;
        validation::optional_max_len("禁忌", data.contraindication.as_deref(), 200)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        if let Some(status) = data.status {
            validation::require_enum("药方状态", status, FORMULA_STATUSES)?;
        }

        let now = Utc::now();
        let item_models = match data.items.as_ref() {
            Some(items) => {
                Self::validate_items(items)?;
                Self::verify_items(db, items).await?;
                Some(Self::build_item_models(items, now, id))
            }
            None => None,
        };

        if let Some(name) = data.formula_name {
            header.formula_name = name.trim().to_string();
        }
        if data.alias.is_some() {
            header.alias = validation::normalize_optional(data.alias);
        }
        if data.efficacy.is_some() {
            header.efficacy = validation::normalize_optional(data.efficacy);
        }
        if data.usage_dosage.is_some() {
            header.usage_dosage = validation::normalize_optional(data.usage_dosage);
        }
        if data.contraindication.is_some() {
            header.contraindication = validation::normalize_optional(data.contraindication);
        }
        if data.remarks.is_some() {
            header.remarks = validation::normalize_optional(data.remarks);
        }
        if let Some(status) = data.status {
            header.status = status;
        }
        header.update_time = now;

        let txn = db.begin().await?;
        FormulaRepository::update_header(&txn, &header).await?;
        if let Some(models) = item_models {
            FormulaRepository::delete_items_by_formula(&txn, id).await?;
            for model in models {
                FormulaRepository::insert_item(&txn, &model).await?;
            }
        }
        txn.commit().await?;

        Self::get_by_id(db, id).await
    }

    /// 删除药方（已被熬药记录引用的药方不可删除）
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        Self::find_header(db, id).await?;
        let used = FormulaRepository::count_decoctions_by_formula(db, id).await?;
        if used > 0 {
            return Err(ApiError::BadRequest(
                "该药方已被熬药记录引用，不能删除".to_string(),
            ));
        }

        let txn = db.begin().await?;
        FormulaRepository::delete_items_by_formula(&txn, id).await?;
        FormulaRepository::delete_header(&txn, id).await?;
        txn.commit().await?;
        Ok(())
    }

    /// 按 ID 查询药方主表，统一“不存在”错误文案
    async fn find_header(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<herb_formula::Model, ApiError> {
        FormulaRepository::find_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("药方不存在".to_string()))
    }

    /// 新建请求校验
    fn validate_create(data: &CreateFormulaRequest) -> Result<(), ApiError> {
        validation::require_text("药方名称", &data.formula_name, 50)?;
        validation::optional_max_len("别名", data.alias.as_deref(), 100)?;
        validation::optional_max_len("功效", data.efficacy.as_deref(), 200)?;
        validation::optional_max_len("用法用量", data.usage_dosage.as_deref(), 200)?;
        validation::optional_max_len("禁忌", data.contraindication.as_deref(), 200)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        validation::require_enum("药方状态", data.status, FORMULA_STATUSES)?;
        Self::validate_items(&data.items)
    }

    /// 明细校验：药味数、药材 ID、剂量、单位及重复项
    fn validate_items(items: &[FormulaItemRequest]) -> Result<(), ApiError> {
        if items.is_empty() {
            return Err(ApiError::BadRequest("药方明细不能为空".to_string()));
        }
        if items.len() > 50 {
            return Err(ApiError::BadRequest("单张药方最多 50 味药材".to_string()));
        }

        let mut seen = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let row = index + 1;
            validation::require_positive_id(&format!("第 {} 行药材 ID", row), item.material_id)?;
            validation::require_text(&format!("第 {} 行单位", row), &item.unit, 20)?;
            validation::require_positive(&format!("第 {} 行每份剂量", row), item.dosage)?;
            validation::require_max_decimal(
                &format!("第 {} 行每份剂量", row),
                item.dosage,
                money::max_quantity(),
            )?;
            validation::optional_max_len(
                &format!("第 {} 行特殊煎法", row),
                item.usage_text.as_deref(),
                200,
            )?;
            if !seen.insert(item.material_id) {
                return Err(ApiError::BadRequest(format!(
                    "第 {} 行药材重复，同一药方不能重复添加同一味药",
                    row
                )));
            }
        }
        Ok(())
    }

    /// 校验药材存在，且每味药的单位都能换算到基础单位 g
    async fn verify_items(
        db: &DatabaseConnection,
        items: &[FormulaItemRequest],
    ) -> Result<(), ApiError> {
        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        if let Some(missing) = material_ids.iter().find(|id| !names.contains_key(id)) {
            return Err(ApiError::BadRequest(format!("药材 ID {} 不存在", missing)));
        }

        let table = ConversionTable::load(db, &material_ids).await?;
        for item in items {
            if !table.has_path(&item.unit, "g", item.material_id) {
                return Err(ApiError::BadRequest(format!(
                    "【{}】缺少从 {} 到 g 的单位换算规则",
                    names
                        .get(&item.material_id)
                        .cloned()
                        .unwrap_or_else(|| format!("药材#{}", item.material_id)),
                    item.unit.trim()
                )));
            }
        }
        Ok(())
    }

    /// 构建药方明细模型（每份剂量按库存精度对齐）
    fn build_item_models(
        items: &[FormulaItemRequest],
        now: chrono::DateTime<Utc>,
        formula_id: i32,
    ) -> Vec<herb_formula_item::Model> {
        items
            .iter()
            .map(|item| herb_formula_item::Model {
                id: 0,
                formula_id,
                material_id: item.material_id,
                dosage: money::round_quantity(item.dosage),
                unit: item.unit.trim().to_string(),
                usage_text: validation::normalize_optional(item.usage_text.clone()),
                sort_no: item.sort_no,
                create_time: now,
                update_time: now,
            })
            .collect()
    }

    /// 药方编号唯一冲突时重试
    async fn insert_with_code_retry(
        db: &DatabaseConnection,
        header: &mut herb_formula::Model,
        items: &[herb_formula_item::Model],
    ) -> Result<i32, ApiError> {
        for attempt in 1..=order_code::MAX_ATTEMPTS {
            header.formula_code = order_code::generate("FM");
            let txn = db.begin().await?;

            match FormulaRepository::insert_header(&txn, header).await {
                Ok(id) => {
                    for item in items {
                        let mut model = item.clone();
                        model.formula_id = id;
                        if let Err(e) = FormulaRepository::insert_item(&txn, &model).await {
                            tracing::error!("创建药方明细失败: {:?}", e);
                            return Err(ApiError::from(e));
                        }
                    }
                    txn.commit().await?;
                    return Ok(id);
                }
                Err(e) if is_unique_violation(&e) && attempt < order_code::MAX_ATTEMPTS => {
                    tracing::warn!(attempt, error = %e, "药方编号冲突，重新生成");
                    txn.rollback().await?;
                }
                Err(e) => {
                    tracing::error!("创建药方失败: {:?}", e);
                    return Err(ApiError::from(e));
                }
            }
        }

        Err(ApiError::Internal("生成药方编号失败，请重试".to_string()))
    }

    /// 组装药方响应
    fn build_response(
        header: herb_formula::Model,
        items: Vec<herb_formula_item::Model>,
        material_names: &HashMap<i32, String>,
    ) -> FormulaResponse {
        let item_count = items.len();
        let items = items
            .into_iter()
            .map(|item| FormulaItemResponse {
                id: item.id,
                formula_id: item.formula_id,
                material_id: item.material_id,
                material_name: material_names
                    .get(&item.material_id)
                    .cloned()
                    .unwrap_or_else(|| format!("药材#{}", item.material_id)),
                dosage: item.dosage,
                unit: item.unit,
                usage_text: item.usage_text,
                sort_no: item.sort_no,
                create_time: item.create_time.to_rfc3339(),
                update_time: item.update_time.to_rfc3339(),
            })
            .collect();

        FormulaResponse {
            id: header.id,
            formula_code: header.formula_code,
            formula_name: header.formula_name,
            alias: header.alias,
            efficacy: header.efficacy,
            usage_dosage: header.usage_dosage,
            contraindication: header.contraindication,
            remarks: header.remarks,
            status: header.status,
            status_text: status_text(header.status).to_string(),
            item_count,
            create_time: header.create_time.to_rfc3339(),
            update_time: header.update_time.to_rfc3339(),
            items,
        }
    }
}
