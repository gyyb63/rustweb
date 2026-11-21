//! 产地业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::ApiError;
use crate::modules::herb::origin::{entity, repository::OriginRepository, model::*};

pub struct OriginService;

impl OriginService {
    /// 创建产地
    pub async fn create(db: &DatabaseConnection, data: CreateOriginRequest) -> Result<OriginResponse, ApiError> {
        // 检查编码唯一性
        if OriginRepository::find_by_code(db, &data.origin_code).await?.is_some() {
            return Err(ApiError::BadRequest("产区编码已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            origin_code: sea_orm::ActiveValue::Set(data.origin_code),
            origin_name: sea_orm::ActiveValue::Set(data.origin_name),
            province: sea_orm::ActiveValue::Set(data.province),
            location: sea_orm::ActiveValue::Set(data.location),
            climate: sea_orm::ActiveValue::Set(data.climate),
            soil: sea_orm::ActiveValue::Set(data.soil),
            description: sea_orm::ActiveValue::Set(data.description),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建产地失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = OriginRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 更新产地
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateOriginRequest) -> Result<OriginResponse, ApiError> {
        let mut model = OriginRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("产地不存在".to_string()))?;

        if let Some(v) = data.origin_name { model.origin_name = v; }
        if let Some(v) = data.province { model.province = Some(v); }
        if let Some(v) = data.location { model.location = Some(v); }
        if let Some(v) = data.climate { model.climate = Some(v); }
        if let Some(v) = data.soil { model.soil = Some(v); }
        if let Some(v) = data.description { model.description = Some(v); }

        // From<Model> 得到的 ActiveModel 字段均为 Unchanged，需显式 Set 业务字段
        let active = entity::ActiveModel {
            id: sea_orm::ActiveValue::Unchanged(model.id),
            origin_code: sea_orm::ActiveValue::Set(model.origin_code),
            origin_name: sea_orm::ActiveValue::Set(model.origin_name),
            province: sea_orm::ActiveValue::Set(model.province),
            location: sea_orm::ActiveValue::Set(model.location),
            climate: sea_orm::ActiveValue::Set(model.climate),
            soil: sea_orm::ActiveValue::Set(model.soil),
            description: sea_orm::ActiveValue::Set(model.description),
            create_time: sea_orm::ActiveValue::Unchanged(model.create_time),
            update_time: sea_orm::ActiveValue::Set(chrono::Utc::now()),
        };

        active.update(db).await.map_err(|e| {
            tracing::error!("更新产地失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = OriginRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    /// 删除产地
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = OriginRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("产地不存在".to_string()))?;

        // TODO: 检查是否被 herb_origin_material 引用，有引用则拒绝删除
        // 可用原生 SQL: select count(1) from herb_origin_material where origin_id = ?

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除产地失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<OriginResponse, ApiError> {
        OriginRepository::find_by_id(db, id).await?
            .map(Into::into)
            .ok_or_else(|| ApiError::NotFound("产地不存在".to_string()))
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: OriginQueryParams,
    ) -> Result<crate::shared::PageResponse<OriginResponse>, ApiError> {
        let (items, total) = OriginRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.province.as_deref(),
            params.keyword.as_deref(),
        ).await?;

        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<OriginOptionResponse>, ApiError> {
        let items = OriginRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}