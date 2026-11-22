//! 采购业务逻辑层

use std::collections::HashMap;

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{EntityTrait, QueryOrder, TransactionTrait};
use crate::shared::{is_unique_violation, money, order_code, validation, ApiError};
use crate::modules::herb::lookup;
use crate::modules::herb::purchase::entity::{
    purchase_order, purchase_item,
};
use crate::modules::herb::purchase::repository::PurchaseRepository;
use crate::modules::herb::purchase::model::*;

/// 采购订单允许的状态：0=待审核, 1=已审核, 2=已入库, 3=已取消
const PURCHASE_STATUSES: &[i32] = &[0, 1, 2, 3];

pub struct PurchaseService;

impl PurchaseService {
    /// 创建采购订单（含明细）
    ///
    /// 整个创建过程放在事务中：表头、明细、金额回写任一步失败都会整体回滚。
    /// 单号采用“时间戳 + 随机后缀”，唯一键冲突时自动重试。
    pub async fn create(
        db: &sea_orm::DatabaseConnection,
        data: CreatePurchaseOrderRequest,
    ) -> Result<PurchaseOrderResponse, ApiError> {
        Self::validate_create(&data)?;

        let purchase_date = validation::parse_date_as_datetime("采购日期", &data.purchase_date)?;
        let now = Utc::now();

        let CreatePurchaseOrderRequest {
            supplier_id,
            status,
            handler,
            remarks,
            items,
            ..
        } = data;

        // 先统一精度并计算合计：表头金额必须严格等于明细小计之和
        let mut item_models = Vec::with_capacity(items.len());
        let mut total_amount = Decimal::ZERO;
        for (index, item) in items.into_iter().enumerate() {
            let row = index + 1;
            let quantity = money::round_quantity(item.quantity);
            let unit_price = money::round_unit_price(item.unit_price);

            validation::require_positive(&format!("第 {} 行采购数量", row), quantity)?;
            validation::require_positive(&format!("第 {} 行单价", row), unit_price)?;
            validation::require_max_decimal(
                &format!("第 {} 行采购数量", row),
                quantity,
                money::max_quantity(),
            )?;
            validation::require_max_decimal(
                &format!("第 {} 行单价", row),
                unit_price,
                money::max_unit_price(),
            )?;

            let total_price = money::line_total(quantity, unit_price);
            validation::require_max_decimal(
                &format!("第 {} 行小计金额", row),
                total_price,
                money::max_item_total(),
            )?;

            total_amount += total_price;
            validation::require_max_decimal("订单总金额", total_amount, money::max_order_total())?;

            // 日期解析失败必须报错，不能静默变成 NULL
            let production_date = validation::parse_optional_date(
                &format!("第 {} 行生产日期", row),
                item.production_date.as_deref(),
            )?;
            let expiry_date = validation::parse_optional_date(
                &format!("第 {} 行有效期至", row),
                item.expiry_date.as_deref(),
            )?;
            if let (Some(production_date), Some(expiry_date)) = (production_date, expiry_date) {
                if expiry_date < production_date {
                    return Err(ApiError::BadRequest(format!(
                        "第 {} 行有效期至不能早于生产日期",
                        row
                    )));
                }
            }

            item_models.push(purchase_item::Model {
                id: 0,
                order_id: 0,
                material_id: item.material_id,
                quantity,
                unit: item.unit.trim().to_string(),
                unit_price,
                total_price,
                batch_no: validation::normalize_optional(item.batch_no),
                production_date,
                expiry_date,
                create_time: now,
                update_time: now,
            });
        }

        let mut order_model = purchase_order::Model {
            id: 0,
            order_code: String::new(),
            supplier_id,
            purchase_date,
            total_amount: money::round_money(total_amount),
            status,
            handler: validation::normalize_optional(handler),
            remarks: validation::normalize_optional(remarks),
            create_time: now,
            update_time: now,
        };

        let order_id = Self::insert_with_code_retry(db, &mut order_model, &item_models).await?;
        Self::get_order_by_id(db, order_id).await
    }

    /// 在事务中插入表头与明细，单号唯一冲突时重试
    async fn insert_with_code_retry(
        db: &sea_orm::DatabaseConnection,
        order: &mut purchase_order::Model,
        items: &[purchase_item::Model],
    ) -> Result<i32, ApiError> {
        for attempt in 1..=order_code::MAX_ATTEMPTS {
            order.order_code = order_code::generate("PO");
            let txn = db.begin().await?;

            match PurchaseRepository::insert_order(&txn, order.clone()).await {
                Ok(result) => {
                    let order_id = result.last_insert_id;
                    for item in items {
                        let mut item_model = item.clone();
                        item_model.order_id = order_id;
                        if let Err(e) = PurchaseRepository::insert_item(&txn, item_model).await {
                            tracing::error!("创建采购明细失败: {:?}", e);
                            return Err(ApiError::from(e));
                        }
                    }
                    txn.commit().await?;
                    return Ok(order_id);
                }
                Err(e) if is_unique_violation(&e) && attempt < order_code::MAX_ATTEMPTS => {
                    tracing::warn!(attempt, error = %e, "采购单号冲突，重新生成");
                    txn.rollback().await?;
                }
                Err(e) => {
                    tracing::error!("创建采购订单失败: {:?}", e);
                    return Err(ApiError::from(e));
                }
            }
        }

        Err(ApiError::Internal("生成采购单号失败，请重试".to_string()))
    }

    /// 创建入参校验
    fn validate_create(data: &CreatePurchaseOrderRequest) -> Result<(), ApiError> {
        if data.items.is_empty() {
            return Err(ApiError::BadRequest("采购明细不能为空".to_string()));
        }
        validation::require_positive_id("供应商 ID", data.supplier_id)?;
        validation::require_enum("订单状态", data.status, PURCHASE_STATUSES)?;
        validation::optional_max_len("经手人", data.handler.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;

        for (index, item) in data.items.iter().enumerate() {
            let row = index + 1;
            validation::require_positive_id(&format!("第 {} 行药材 ID", row), item.material_id)?;
            validation::require_text(&format!("第 {} 行单位", row), &item.unit, 20)?;
            validation::optional_max_len(
                &format!("第 {} 行批次号", row),
                item.batch_no.as_deref(),
                50,
            )?;
        }

        Ok(())
    }

    /// 更新入参校验
    fn validate_update(data: &UpdatePurchaseOrderRequest) -> Result<(), ApiError> {
        if let Some(supplier_id) = data.supplier_id {
            validation::require_positive_id("供应商 ID", supplier_id)?;
        }
        if let Some(status) = data.status {
            validation::require_enum("订单状态", status, PURCHASE_STATUSES)?;
        }
        validation::optional_max_len("经手人", data.handler.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        Ok(())
    }

    /// 组装采购订单响应（回填供应商 / 药材名称）
    fn build_order_response(
        order: purchase_order::Model,
        items: Vec<purchase_item::Model>,
        supplier_names: &HashMap<i32, String>,
        material_names: &HashMap<i32, String>,
    ) -> PurchaseOrderResponse {
        let supplier_name = supplier_names.get(&order.supplier_id).cloned();

        PurchaseOrderResponse {
            id: order.id,
            order_code: order.order_code,
            supplier_id: order.supplier_id,
            supplier_name,
            purchase_date: order.purchase_date.format("%Y-%m-%d %H:%M:%S").to_string(),
            total_amount: order.total_amount,
            status: order.status,
            handler: order.handler,
            remarks: order.remarks,
            create_time: order.create_time.to_rfc3339(),
            update_time: order.update_time.to_rfc3339(),
            items: items
                .into_iter()
                .map(|it| {
                    let material_name = material_names.get(&it.material_id).cloned();
                    PurchaseItemResponse {
                        id: it.id,
                        order_id: it.order_id,
                        material_id: it.material_id,
                        material_name,
                        quantity: it.quantity,
                        unit: it.unit,
                        unit_price: it.unit_price,
                        total_price: it.total_price,
                        batch_no: it.batch_no,
                        production_date: it.production_date.map(|d| d.format("%Y-%m-%d").to_string()),
                        expiry_date: it.expiry_date.map(|d| d.format("%Y-%m-%d").to_string()),
                        create_time: it.create_time.to_rfc3339(),
                        update_time: it.update_time.to_rfc3339(),
                    }
                })
                .collect(),
        }
    }

    /// 获取采购订单详情（含明细）
    pub async fn get_order_by_id(db: &sea_orm::DatabaseConnection, id: i32) -> Result<PurchaseOrderResponse, ApiError> {
        let order = PurchaseRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("采购订单不存在".to_string()))?;
        let items = PurchaseRepository::find_items_by_order(db, id).await?;

        let supplier_names = lookup::supplier_name_map(db, &[order.supplier_id]).await?;
        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let material_names = lookup::material_name_map(db, &material_ids).await?;

        Ok(Self::build_order_response(
            order,
            items,
            &supplier_names,
            &material_names,
        ))
    }

    /// 更新采购订单
    pub async fn update_order(
        db: &sea_orm::DatabaseConnection,
        id: i32,
        data: UpdatePurchaseOrderRequest,
    ) -> Result<PurchaseOrderResponse, ApiError> {
        Self::validate_update(&data)?;

        let mut order = PurchaseRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("采购订单不存在".to_string()))?;

        if let Some(v) = data.supplier_id { order.supplier_id = v; }
        if let Some(v) = data.purchase_date {
            order.purchase_date = validation::parse_date_as_datetime("采购日期", &v)?;
        }
        if let Some(v) = data.status { order.status = v; }
        if let Some(v) = data.handler {
            order.handler = validation::normalize_optional(Some(v));
        }
        if let Some(v) = data.remarks {
            order.remarks = validation::normalize_optional(Some(v));
        }

        order.update_time = Utc::now();

        PurchaseRepository::update_order(db, id, order).await
            .map_err(|e| {
                tracing::error!("更新采购订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Self::get_order_by_id(db, id).await
    }

    /// 删除采购订单（级联删除明细，整体在一个事务中）
    pub async fn delete_order(db: &sea_orm::DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let txn = db.begin().await?;

        if PurchaseRepository::find_order_by_id(&txn, id).await?.is_none() {
            return Err(ApiError::NotFound("采购订单不存在".to_string()));
        }

        let affected = PurchaseRepository::delete_order(&txn, id).await?;
        if affected == 0 {
            return Err(ApiError::NotFound("采购订单不存在".to_string()));
        }

        txn.commit().await?;
        Ok(())
    }

    /// 分页列表
    pub async fn list_orders(
        db: &sea_orm::DatabaseConnection,
        params: PurchaseOrderQueryParams,
    ) -> Result<crate::shared::PageResponse<PurchaseOrderResponse>, ApiError> {
        let (orders, total) = PurchaseRepository::find_order_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.supplier_id,
            params.status,
        ).await?;

        let order_ids: Vec<i32> = orders.iter().map(|order| order.id).collect();
        let all_items = PurchaseRepository::find_items_by_order_ids(db, &order_ids).await?;

        let supplier_ids: Vec<i32> = orders.iter().map(|order| order.supplier_id).collect();
        let material_ids: Vec<i32> = all_items.iter().map(|item| item.material_id).collect();
        let supplier_names = lookup::supplier_name_map(db, &supplier_ids).await?;
        let material_names = lookup::material_name_map(db, &material_ids).await?;

        let mut grouped_items: HashMap<i32, Vec<purchase_item::Model>> = HashMap::new();
        for item in all_items {
            grouped_items.entry(item.order_id).or_default().push(item);
        }

        let list = orders
            .into_iter()
            .map(|order| {
                let items = grouped_items.remove(&order.id).unwrap_or_default();
                Self::build_order_response(order, items, &supplier_names, &material_names)
            })
            .collect();

        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部订单选项 (下拉用)
    pub async fn all_order_options(db: &sea_orm::DatabaseConnection) -> Result<Vec<PurchaseOrderOptionResponse>, ApiError> {
        let orders = purchase_order::Entity::find()
            .order_by_desc(purchase_order::Column::Id)
            .all(db)
            .await
            .map_err(|e| {
                tracing::error!("查询采购订单选项失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;
        Ok(orders.into_iter().map(|o| PurchaseOrderOptionResponse {
            id: o.id,
            order_code: o.order_code,
            supplier_id: o.supplier_id,
        }).collect())
    }
}
