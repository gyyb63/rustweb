//! 销售业务逻辑层

use std::collections::HashMap;

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::{EntityTrait, QueryOrder, TransactionTrait};
use crate::shared::{is_unique_violation, money, order_code, validation, ApiError};
use crate::modules::herb::lookup;
use crate::modules::herb::sale::entity::{
    sale_order, sale_item,
};
use crate::modules::herb::sale::repository::SaleRepository;
use crate::modules::herb::sale::model::*;

/// 销售订单允许的状态：0=待出库, 1=已出库, 2=已取消
const SALE_STATUSES: &[i32] = &[0, 1, 2];

pub struct SaleService;

impl SaleService {
    /// 创建销售订单（含明细）
    ///
    /// 整个创建过程放在事务中：表头、明细、金额回写任一步失败都会整体回滚。
    /// 单号采用“时间戳 + 随机后缀”，唯一键冲突时自动重试。
    pub async fn create(
        db: &sea_orm::DatabaseConnection,
        data: CreateSaleOrderRequest,
    ) -> Result<SaleOrderResponse, ApiError> {
        Self::validate_create(&data)?;

        let sale_date = validation::parse_date_as_datetime("销售日期", &data.sale_date)?;
        let now = Utc::now();

        let CreateSaleOrderRequest {
            customer_id,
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

            validation::require_positive(&format!("第 {} 行销售数量", row), quantity)?;
            validation::require_positive(&format!("第 {} 行单价", row), unit_price)?;
            validation::require_max_decimal(
                &format!("第 {} 行销售数量", row),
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

            item_models.push(sale_item::Model {
                id: 0,
                order_id: 0,
                material_id: item.material_id,
                quantity,
                unit: item.unit.trim().to_string(),
                unit_price,
                total_price,
                batch_no: validation::normalize_optional(item.batch_no),
                create_time: now,
                update_time: now,
            });
        }

        let mut order_model = sale_order::Model {
            id: 0,
            order_code: String::new(),
            customer_id,
            sale_date,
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
        order: &mut sale_order::Model,
        items: &[sale_item::Model],
    ) -> Result<i32, ApiError> {
        for attempt in 1..=order_code::MAX_ATTEMPTS {
            order.order_code = order_code::generate("SO");
            let txn = db.begin().await?;

            match SaleRepository::insert_order(&txn, order.clone()).await {
                Ok(result) => {
                    let order_id = result.last_insert_id;
                    for item in items {
                        let mut item_model = item.clone();
                        item_model.order_id = order_id;
                        if let Err(e) = SaleRepository::insert_item(&txn, item_model).await {
                            tracing::error!("创建销售明细失败: {:?}", e);
                            return Err(ApiError::from(e));
                        }
                    }
                    txn.commit().await?;
                    return Ok(order_id);
                }
                Err(e) if is_unique_violation(&e) && attempt < order_code::MAX_ATTEMPTS => {
                    tracing::warn!(attempt, error = %e, "销售单号冲突，重新生成");
                    txn.rollback().await?;
                }
                Err(e) => {
                    tracing::error!("创建销售订单失败: {:?}", e);
                    return Err(ApiError::from(e));
                }
            }
        }

        Err(ApiError::Internal("生成销售单号失败，请重试".to_string()))
    }

    /// 创建入参校验
    fn validate_create(data: &CreateSaleOrderRequest) -> Result<(), ApiError> {
        if data.items.is_empty() {
            return Err(ApiError::BadRequest("销售明细不能为空".to_string()));
        }
        validation::require_positive_id("客户 ID", data.customer_id)?;
        validation::require_enum("订单状态", data.status, SALE_STATUSES)?;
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
    fn validate_update(data: &UpdateSaleOrderRequest) -> Result<(), ApiError> {
        if let Some(customer_id) = data.customer_id {
            validation::require_positive_id("客户 ID", customer_id)?;
        }
        if let Some(status) = data.status {
            validation::require_enum("订单状态", status, SALE_STATUSES)?;
        }
        validation::optional_max_len("经手人", data.handler.as_deref(), 50)?;
        validation::optional_max_len("备注", data.remarks.as_deref(), 200)?;
        Ok(())
    }

    /// 组装销售订单响应（回填客户 / 药材名称）
    fn build_order_response(
        order: sale_order::Model,
        items: Vec<sale_item::Model>,
        customer_names: &HashMap<i32, String>,
        material_names: &HashMap<i32, String>,
    ) -> SaleOrderResponse {
        let customer_name = customer_names.get(&order.customer_id).cloned();

        SaleOrderResponse {
            id: order.id,
            order_code: order.order_code,
            customer_id: order.customer_id,
            customer_name,
            sale_date: order.sale_date.format("%Y-%m-%d %H:%M:%S").to_string(),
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
                    SaleItemResponse {
                        id: it.id,
                        order_id: it.order_id,
                        material_id: it.material_id,
                        material_name,
                        quantity: it.quantity,
                        unit: it.unit,
                        unit_price: it.unit_price,
                        total_price: it.total_price,
                        batch_no: it.batch_no,
                        create_time: it.create_time.to_rfc3339(),
                        update_time: it.update_time.to_rfc3339(),
                    }
                })
                .collect(),
        }
    }

    /// 获取销售订单详情（含明细）
    pub async fn get_order_by_id(db: &sea_orm::DatabaseConnection, id: i32) -> Result<SaleOrderResponse, ApiError> {
        let order = SaleRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("销售订单不存在".to_string()))?;
        let items = SaleRepository::find_items_by_order(db, id).await?;

        let customer_names = lookup::customer_name_map(db, &[order.customer_id]).await?;
        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let material_names = lookup::material_name_map(db, &material_ids).await?;

        Ok(Self::build_order_response(
            order,
            items,
            &customer_names,
            &material_names,
        ))
    }

    /// 更新销售订单
    pub async fn update_order(
        db: &sea_orm::DatabaseConnection,
        id: i32,
        data: UpdateSaleOrderRequest,
    ) -> Result<SaleOrderResponse, ApiError> {
        Self::validate_update(&data)?;

        let mut order = SaleRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("销售订单不存在".to_string()))?;

        if let Some(v) = data.customer_id { order.customer_id = v; }
        if let Some(v) = data.sale_date {
            order.sale_date = validation::parse_date_as_datetime("销售日期", &v)?;
        }
        if let Some(v) = data.status { order.status = v; }
        if let Some(v) = data.handler {
            order.handler = validation::normalize_optional(Some(v));
        }
        if let Some(v) = data.remarks {
            order.remarks = validation::normalize_optional(Some(v));
        }

        order.update_time = Utc::now();

        SaleRepository::update_order(db, id, order).await
            .map_err(|e| {
                tracing::error!("更新销售订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Self::get_order_by_id(db, id).await
    }

    /// 删除销售订单（级联删除明细，整体在一个事务中）
    pub async fn delete_order(db: &sea_orm::DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let txn = db.begin().await?;

        if SaleRepository::find_order_by_id(&txn, id).await?.is_none() {
            return Err(ApiError::NotFound("销售订单不存在".to_string()));
        }

        let affected = SaleRepository::delete_order(&txn, id).await?;
        if affected == 0 {
            return Err(ApiError::NotFound("销售订单不存在".to_string()));
        }

        txn.commit().await?;
        Ok(())
    }

    /// 分页列表
    pub async fn list_orders(
        db: &sea_orm::DatabaseConnection,
        params: SaleOrderQueryParams,
    ) -> Result<crate::shared::PageResponse<SaleOrderResponse>, ApiError> {
        let (orders, total) = SaleRepository::find_order_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.customer_id,
            params.status,
        ).await?;

        let order_ids: Vec<i32> = orders.iter().map(|order| order.id).collect();
        let all_items = SaleRepository::find_items_by_order_ids(db, &order_ids).await?;

        let customer_ids: Vec<i32> = orders.iter().map(|order| order.customer_id).collect();
        let material_ids: Vec<i32> = all_items.iter().map(|item| item.material_id).collect();
        let customer_names = lookup::customer_name_map(db, &customer_ids).await?;
        let material_names = lookup::material_name_map(db, &material_ids).await?;

        let mut grouped_items: HashMap<i32, Vec<sale_item::Model>> = HashMap::new();
        for item in all_items {
            grouped_items.entry(item.order_id).or_default().push(item);
        }

        let list = orders
            .into_iter()
            .map(|order| {
                let items = grouped_items.remove(&order.id).unwrap_or_default();
                Self::build_order_response(order, items, &customer_names, &material_names)
            })
            .collect();

        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部订单选项 (下拉用)
    pub async fn all_order_options(db: &sea_orm::DatabaseConnection) -> Result<Vec<SaleOrderOptionResponse>, ApiError> {
        let orders = sale_order::Entity::find()
            .order_by_desc(sale_order::Column::Id)
            .all(db)
            .await
            .map_err(|e| {
                tracing::error!("查询销售订单选项失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;
        Ok(orders.into_iter().map(|o| SaleOrderOptionResponse {
            id: o.id,
            order_code: o.order_code,
            customer_id: o.customer_id,
        }).collect())
    }
}
