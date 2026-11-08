//! 库存业务逻辑层

use chrono::NaiveDate;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::ApiError;
use crate::modules::herb::inventory::{entity, repository::InventoryRepository, model::*};

pub struct InventoryService;

impl InventoryService {
    /// 创建库存记录
    pub async fn create(db: &DatabaseConnection, data: CreateInventoryRequest) -> Result<InventoryResponse, ApiError> {
        // 检查同一药材同一批次是否已存在
        if InventoryRepository::find_by_material_and_batch(db, data.material_id, &data.batch_no).await?.is_some() {
            return Err(ApiError::BadRequest("该药材该批次库存已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            material_id: sea_orm::ActiveValue::Set(data.material_id),
            batch_no: sea_orm::ActiveValue::Set(data.batch_no),
            quantity: sea_orm::ActiveValue::Set(data.quantity),
            available_quantity: sea_orm::ActiveValue::Set(data.available_quantity),
            unit: sea_orm::ActiveValue::Set(data.unit),
            unit_price: sea_orm::ActiveValue::Set(data.unit_price),
            in_date: sea_orm::ActiveValue::Set(
                data.in_date.as_deref()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
            ),
            expiry_date: sea_orm::ActiveValue::Set(
                data.expiry_date.as_deref()
                    .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
            ),
            location: sea_orm::ActiveValue::Set(data.location),
            status: sea_orm::ActiveValue::Set(data.status),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建库存记录失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = InventoryRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 更新库存
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateInventoryRequest) -> Result<InventoryResponse, ApiError> {
        let mut model = InventoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("库存记录不存在".to_string()))?;

        if let Some(v) = data.material_id { model.material_id = v; }
        if let Some(v) = data.batch_no { model.batch_no = v; }
        if let Some(v) = data.quantity { model.quantity = v; }
        if let Some(v) = data.available_quantity { model.available_quantity = v; }
        if let Some(v) = data.unit { model.unit = v; }
        if let Some(v) = data.unit_price { model.unit_price = v; }
        if let Some(v) = data.in_date {
            model.in_date = chrono::DateTime::parse_from_rfc3339(&v)
                .ok()
                .map(|dt| dt.with_timezone(&chrono::Utc));
        }
        if let Some(v) = data.expiry_date {
            model.expiry_date = NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok();
        }
        if let Some(v) = data.location { model.location = Some(v); }
        if let Some(v) = data.status { model.status = v; }

        let mut active: entity::ActiveModel = model.into();
        active.update_time = sea_orm::ActiveValue::Set(chrono::Utc::now());

        active.update(db).await.map_err(|e| {
            tracing::error!("更新库存记录失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = InventoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    /// 删除库存
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = InventoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("库存记录不存在".to_string()))?;

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除库存记录失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<InventoryResponse, ApiError> {
        InventoryRepository::find_by_id(db, id).await?
            .map(Into::into)
            .ok_or_else(|| ApiError::NotFound("库存记录不存在".to_string()))
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: InventoryQueryParams,
    ) -> Result<crate::shared::PageResponse<InventoryResponse>, ApiError> {
        let (items, total) = InventoryRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.material_id,
            params.batch_no.as_deref(),
            params.status,
        ).await?;

        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<InventoryOptionResponse>, ApiError> {
        let items = InventoryRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}
