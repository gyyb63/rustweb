//! 供应商业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::ApiError;
use crate::modules::herb::supplier::{entity, repository::SupplierRepository, model::*};

pub struct SupplierService;

impl SupplierService {
    /// 创建供应商
    pub async fn create(db: &DatabaseConnection, data: CreateSupplierRequest) -> Result<SupplierResponse, ApiError> {
        // 检查编码唯一性
        if SupplierRepository::find_by_code(db, &data.supplier_code).await?.is_some() {
            return Err(ApiError::BadRequest("供应商编码已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            supplier_code: sea_orm::ActiveValue::Set(data.supplier_code),
            supplier_name: sea_orm::ActiveValue::Set(data.supplier_name),
            contact_person: sea_orm::ActiveValue::Set(data.contact_person),
            phone: sea_orm::ActiveValue::Set(data.phone),
            address: sea_orm::ActiveValue::Set(data.address),
            qualification: sea_orm::ActiveValue::Set(data.qualification),
            level: sea_orm::ActiveValue::Set(data.level),
            credit_score: sea_orm::ActiveValue::Set(data.credit_score),
            status: sea_orm::ActiveValue::Set(data.status),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建供应商失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = SupplierRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 更新供应商
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateSupplierRequest) -> Result<SupplierResponse, ApiError> {
        let mut model = SupplierRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("供应商不存在".to_string()))?;

        if let Some(v) = data.supplier_name { model.supplier_name = v; }
        if let Some(v) = data.contact_person { model.contact_person = Some(v); }
        if let Some(v) = data.phone { model.phone = Some(v); }
        if let Some(v) = data.address { model.address = Some(v); }
        if let Some(v) = data.qualification { model.qualification = Some(v); }
        if let Some(v) = data.level { model.level = v; }
        if let Some(v) = data.credit_score { model.credit_score = v; }
        if let Some(v) = data.status { model.status = v; }

        // From<Model> 得到的 ActiveModel 字段均为 Unchanged，需显式 Set 业务字段
        let active = entity::ActiveModel {
            id: sea_orm::ActiveValue::Unchanged(model.id),
            supplier_code: sea_orm::ActiveValue::Set(model.supplier_code),
            supplier_name: sea_orm::ActiveValue::Set(model.supplier_name),
            contact_person: sea_orm::ActiveValue::Set(model.contact_person),
            phone: sea_orm::ActiveValue::Set(model.phone),
            address: sea_orm::ActiveValue::Set(model.address),
            qualification: sea_orm::ActiveValue::Set(model.qualification),
            level: sea_orm::ActiveValue::Set(model.level),
            credit_score: sea_orm::ActiveValue::Set(model.credit_score),
            status: sea_orm::ActiveValue::Set(model.status),
            create_time: sea_orm::ActiveValue::Unchanged(model.create_time),
            update_time: sea_orm::ActiveValue::Set(chrono::Utc::now()),
        };

        active.update(db).await.map_err(|e| {
            tracing::error!("更新供应商失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = SupplierRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    /// 删除供应商
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = SupplierRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("供应商不存在".to_string()))?;

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除供应商失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<SupplierResponse, ApiError> {
        SupplierRepository::find_by_id(db, id).await?
            .map(Into::into)
            .ok_or_else(|| ApiError::NotFound("供应商不存在".to_string()))
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: SupplierQueryParams,
    ) -> Result<crate::shared::PageResponse<SupplierResponse>, ApiError> {
        let (items, total) = SupplierRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.status,
        ).await?;

        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<SupplierOptionResponse>, ApiError> {
        let items = SupplierRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}
