//! 销售业务逻辑层

use chrono::NaiveDate;
use rust_decimal::Decimal;
use sea_orm::{EntityTrait, QueryOrder};
use crate::shared::ApiError;
use crate::modules::herb::sale::entity::{
    sale_order, sale_item,
};
use crate::modules::herb::sale::repository::SaleRepository;
use crate::modules::herb::sale::model::*;

pub struct SaleService;

impl SaleService {
    /// 创建销售订单（含明细）
    pub async fn create(
        db: &sea_orm::DatabaseConnection,
        data: CreateSaleOrderRequest,
    ) -> Result<SaleOrderResponse, ApiError> {
        let order_code = format!("SO_{}", chrono::Utc::now().format("%Y%m%d%H%M%S"));

        let sale_date = NaiveDate::parse_from_str(&data.sale_date, "%Y-%m-%d")
            .map_err(|_| ApiError::BadRequest("销售日期格式应为 YYYY-MM-DD".to_string()))?
            .and_hms_opt(0, 0, 0)
            .ok_or_else(|| ApiError::BadRequest("无效的销售日期".to_string()))?
            .and_utc();

        let now = chrono::Utc::now();

        let order_model = sale_order::Model {
            id: 0,
            order_code: order_code.clone(),
            customer_id: data.customer_id,
            sale_date,
            total_amount: Decimal::ZERO,
            status: data.status,
            handler: data.handler,
            remarks: data.remarks,
            create_time: now,
            update_time: now,
        };

        let insert_result = SaleRepository::insert_order(db, order_model).await
            .map_err(|e| {
                tracing::error!("创建销售订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let order_id = insert_result.last_insert_id;

        let mut total_amount = Decimal::ZERO;
        for item in data.items {
            let total_price = item.quantity * item.unit_price;
            total_amount += total_price;

            let item_model = sale_item::Model {
                id: 0,
                order_id,
                material_id: item.material_id,
                quantity: item.quantity,
                unit: item.unit,
                unit_price: item.unit_price,
                total_price,
                batch_no: item.batch_no,
                create_time: now,
                update_time: now,
            };

            SaleRepository::insert_item(db, item_model).await
                .map_err(|e| {
                    tracing::error!("创建销售明细失败: {:?}", e);
                    ApiError::Internal("服务器内部错误".to_string())
                })?;
        }

        // 更新订单总金额
        let mut order = SaleRepository::find_order_by_id(db, order_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;
        order.total_amount = total_amount;
        SaleRepository::update_order(db, order_id, order).await
            .map_err(|e| {
                tracing::error!("更新销售订单金额失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Self::get_order_by_id(db, order_id).await
    }

    /// 获取销售订单详情（含明细）
    pub async fn get_order_by_id(db: &sea_orm::DatabaseConnection, id: i32) -> Result<SaleOrderResponse, ApiError> {
        let order = SaleRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("销售订单不存在".to_string()))?;
        let items = SaleRepository::find_items_by_order(db, id).await?;

        Ok(SaleOrderResponse {
            id: order.id,
            order_code: order.order_code,
            customer_id: order.customer_id,
            sale_date: order.sale_date.format("%Y-%m-%d %H:%M:%S").to_string(),
            total_amount: order.total_amount,
            status: order.status,
            handler: order.handler,
            remarks: order.remarks,
            create_time: order.create_time.to_rfc3339(),
            update_time: order.update_time.to_rfc3339(),
            items: items.into_iter().map(|it| SaleItemResponse {
                id: it.id,
                order_id: it.order_id,
                material_id: it.material_id,
                quantity: it.quantity,
                unit: it.unit,
                unit_price: it.unit_price,
                total_price: it.total_price,
                batch_no: it.batch_no,
                create_time: it.create_time.to_rfc3339(),
                update_time: it.update_time.to_rfc3339(),
            }).collect(),
        })
    }

    /// 更新销售订单
    pub async fn update_order(
        db: &sea_orm::DatabaseConnection,
        id: i32,
        data: UpdateSaleOrderRequest,
    ) -> Result<SaleOrderResponse, ApiError> {
        let mut order = SaleRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("销售订单不存在".to_string()))?;

        if let Some(v) = data.customer_id { order.customer_id = v; }
        if let Some(v) = data.sale_date {
            order.sale_date = NaiveDate::parse_from_str(&v, "%Y-%m-%d")
                .map_err(|_| ApiError::BadRequest("销售日期格式应为 YYYY-MM-DD".to_string()))?
                .and_hms_opt(0, 0, 0)
                .ok_or_else(|| ApiError::BadRequest("无效的销售日期".to_string()))?
                .and_utc();
        }
        if let Some(v) = data.status { order.status = v; }
        if let Some(v) = data.handler { order.handler = Some(v); }
        if let Some(v) = data.remarks { order.remarks = Some(v); }

        order.update_time = chrono::Utc::now();

        SaleRepository::update_order(db, id, order).await
            .map_err(|e| {
                tracing::error!("更新销售订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Self::get_order_by_id(db, id).await
    }

    /// 删除销售订单（级联删除明细）
    pub async fn delete_order(db: &sea_orm::DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = SaleRepository::find_order_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("销售订单不存在".to_string()))?;

        SaleRepository::delete_order(db, id).await
            .map_err(|e| {
                tracing::error!("删除销售订单失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 分页列表
    pub async fn list_orders(
        db: &sea_orm::DatabaseConnection,
        params: SaleOrderQueryParams,
    ) -> Result<crate::shared::PageResponse<SaleOrderResponse>, ApiError> {
        let (items, total) = SaleRepository::find_order_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.customer_id,
            params.status,
        ).await?;

        let mut list = Vec::new();
        for order in items {
            let order_items = SaleRepository::find_items_by_order(db, order.id).await?;
            list.push(SaleOrderResponse {
                id: order.id,
                order_code: order.order_code,
                customer_id: order.customer_id,
                sale_date: order.sale_date.format("%Y-%m-%d %H:%M:%S").to_string(),
                total_amount: order.total_amount,
                status: order.status,
                handler: order.handler,
                remarks: order.remarks,
                create_time: order.create_time.to_rfc3339(),
                update_time: order.update_time.to_rfc3339(),
                items: order_items.into_iter().map(|it| SaleItemResponse {
                    id: it.id,
                    order_id: it.order_id,
                    material_id: it.material_id,
                    quantity: it.quantity,
                    unit: it.unit,
                    unit_price: it.unit_price,
                    total_price: it.total_price,
                    batch_no: it.batch_no,
                    create_time: it.create_time.to_rfc3339(),
                    update_time: it.update_time.to_rfc3339(),
                }).collect(),
            });
        }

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
