//! 采购业务逻辑层

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sea_orm::{EntityTrait, QueryOrder};
use crate::shared::ApiError;
use crate::modules::herb::purchase::entity::{
    purchase_order, purchase_item,
};
use crate::modules::herb::purchase::repository::PurchaseRepository;
use crate::modules::herb::purchase::model::*;

pub struct PurchaseService;

impl PurchaseService {
    /// 创建采购订单（含明细）
    pub async fn create(
        db: &sea_orm::DatabaseConnection,
        data: CreatePurchaseOrderRequest,
    ) -> Result<PurchaseOrderResponse, ApiError> {
        let order_code = format!("PO_{}", chrono::Utc::now().format("%Y%m%d%H%M%S"));

        let purchase_date = NaiveDate::parse_from_str(&data.purchase_date, "%Y-%m-%d")
            .map_err(|_| ApiError::BadRequest("采购日期格式应为 YYYY-MM-DD".to_string()))?
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| ApiError::BadRequest("无效的采购日期".to_string()))?
            .and_utc();

        let now = chrono::Utc::now();

        let order_model = purchase_order::Model {
            id: 0,
            order_code: order_code.clone(),
            supplier_id: data.supplier_id,
            purchase_date,
            total_amount: Decimal::ZERO,
            status: data.status,
            handler: data.handler,
            remarks: data.remarks,
            create_time: now,
            update_time: now,
        };

        let insert_result = PurchaseRepository::insert_order(db, order_model).await
            .map_err(|e| {
                tracing::error!("创建采购订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let order_id = insert_result.last_insert_id;

        let mut total_amount = Decimal::ZERO;
        for item in data.items {
            let total_price = item.quantity * item.unit_price;
            total_amount += total_price;

            let item_model = purchase_item::Model {
                id: 0,
                order_id,
                material_id: item.material_id,
                quantity: item.quantity,
                unit: item.unit,
                unit_price: item.unit_price,
                total_price,
                batch_no: item.batch_no,
                production_date: item.production_date.as_deref()
                    .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()),
                expiry_date: item.expiry_date.as_deref()
                    .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()),
                create_time: now,
                update_time: now,
            };

            PurchaseRepository::insert_item(db, item_model).await
                .map_err(|e| {
                    tracing::error!("创建采购明细失败: {:?}", e);
                    ApiError::Internal("服务器内部错误".to_string())
                })?;
        }

        // 更新订单总金额
        let mut order = PurchaseRepository::find_order_by_id(db, order_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;
        order.total_amount = total_amount;
        PurchaseRepository::update_order(db, order_id, order).await
            .map_err(|e| {
                tracing::error!("更新采购订单金额失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Self::get_order_by_id(db, order_id).await
    }

    /// 获取采购订单详情（含明细）
    pub async fn get_order_by_id(db: &sea_orm::DatabaseConnection, id: i32) -> Result<PurchaseOrderResponse, ApiError> {
        let order = PurchaseRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("采购订单不存在".to_string()))?;
        let items = PurchaseRepository::find_items_by_order(db, id).await?;

        Ok(PurchaseOrderResponse {
            id: order.id,
            order_code: order.order_code,
            supplier_id: order.supplier_id,
            purchase_date: order.purchase_date.format("%Y-%m-%d %H:%M:%S").to_string(),
            total_amount: order.total_amount,
            status: order.status,
            handler: order.handler,
            remarks: order.remarks,
            create_time: order.create_time.to_rfc3339(),
            update_time: order.update_time.to_rfc3339(),
            items: items.into_iter().map(|it| PurchaseItemResponse {
                id: it.id,
                order_id: it.order_id,
                material_id: it.material_id,
                quantity: it.quantity,
                unit: it.unit,
                unit_price: it.unit_price,
                total_price: it.total_price,
                batch_no: it.batch_no,
                production_date: it.production_date.map(|d| d.format("%Y-%m-%d").to_string()),
                expiry_date: it.expiry_date.map(|d| d.format("%Y-%m-%d").to_string()),
                create_time: it.create_time.to_rfc3339(),
                update_time: it.update_time.to_rfc3339(),
            }).collect(),
        })
    }

    /// 更新采购订单
    pub async fn update_order(
        db: &sea_orm::DatabaseConnection,
        id: i32,
        data: UpdatePurchaseOrderRequest,
    ) -> Result<PurchaseOrderResponse, ApiError> {
        let mut order = PurchaseRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("采购订单不存在".to_string()))?;

        if let Some(v) = data.supplier_id { order.supplier_id = v; }
        if let Some(v) = data.purchase_date {
            order.purchase_date = NaiveDate::parse_from_str(&v, "%Y-%m-%d")
                .map_err(|_| ApiError::BadRequest("采购日期格式应为 YYYY-MM-DD".to_string()))?
                .and_hms_opt(0, 0, 0)
                .ok_or_else(|| ApiError::BadRequest("无效的采购日期".to_string()))?
                .and_utc();
        }
        if let Some(v) = data.status { order.status = v; }
        if let Some(v) = data.handler { order.handler = Some(v); }
        if let Some(v) = data.remarks { order.remarks = Some(v); }

        order.update_time = chrono::Utc::now();

        PurchaseRepository::update_order(db, id, order).await
            .map_err(|e| {
                tracing::error!("更新采购订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Self::get_order_by_id(db, id).await
    }

    /// 删除采购订单（级联删除明细）
    pub async fn delete_order(db: &sea_orm::DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = PurchaseRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("采购订单不存在".to_string()))?;

        PurchaseRepository::delete_order(db, id).await
            .map_err(|e| {
                tracing::error!("删除采购订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 分页列表
    pub async fn list_orders(
        db: &sea_orm::DatabaseConnection,
        params: PurchaseOrderQueryParams,
    ) -> Result<crate::shared::PageResponse<PurchaseOrderResponse>, ApiError> {
        let (items, total) = PurchaseRepository::find_order_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.supplier_id,
            params.status,
        ).await?;

        let mut list = Vec::new();
        for order in items {
            let order_items = PurchaseRepository::find_items_by_order(db, order.id).await?;
            list.push(PurchaseOrderResponse {
                id: order.id,
                order_code: order.order_code,
                supplier_id: order.supplier_id,
                purchase_date: order.purchase_date.format("%Y-%m-%d %H:%M:%S").to_string(),
                total_amount: order.total_amount,
                status: order.status,
                handler: order.handler,
                remarks: order.remarks,
                create_time: order.create_time.to_rfc3339(),
                update_time: order.update_time.to_rfc3339(),
                items: order_items.into_iter().map(|it| PurchaseItemResponse {
                    id: it.id,
                    order_id: it.order_id,
                    material_id: it.material_id,
                    quantity: it.quantity,
                    unit: it.unit,
                    unit_price: it.unit_price,
                    total_price: it.total_price,
                    batch_no: it.batch_no,
                    production_date: it.production_date.map(|d| d.format("%Y-%m-%d").to_string()),
                    expiry_date: it.expiry_date.map(|d| d.format("%Y-%m-%d").to_string()),
                    create_time: it.create_time.to_rfc3339(),
                    update_time: it.update_time.to_rfc3339(),
                }).collect(),
            });
        }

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
