//! 品种业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::interceptors::ApiError;
use crate::herb::herb_material::{entity, repository::MaterialRepository, model::*};
use crate::herb::herb_category::repository::CategoryRepository;

pub struct MaterialService;

impl MaterialService {
    /// 创建品种
    pub async fn create(db: &DatabaseConnection, data: CreateMaterialRequest) -> Result<MaterialResponse, ApiError> {
        // 1. 校验编码唯一性
        if MaterialRepository::find_by_code(db, &data.material_code).await?.is_some() {
            return Err(ApiError::BadRequest("品种编码已存在".to_string()));
        }

        // 2. 校验分类存在性 (category_id != 0 时)
        if data.category_id != 0 {
            CategoryRepository::find_by_id(db, data.category_id).await?
                .ok_or_else(|| ApiError::BadRequest("分类不存在".to_string()))?;
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            material_code: sea_orm::ActiveValue::Set(data.material_code),
            material_name: sea_orm::ActiveValue::Set(data.material_name),
            category_id: sea_orm::ActiveValue::Set(data.category_id),
            description: sea_orm::ActiveValue::Set(data.description),
            status: sea_orm::ActiveValue::Set(data.status),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建品种失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = MaterialRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 更新品种
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateMaterialRequest) -> Result<MaterialResponse, ApiError> {
        let model = MaterialRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("品种不存在".to_string()))?;

        // 校验分类变更
        if let Some(new_cid) = data.category_id {
            if new_cid != 0 {
                CategoryRepository::find_by_id(db, new_cid).await?
                    .ok_or_else(|| ApiError::BadRequest("分类不存在".to_string()))?;
            }
        }

        let mut active: entity::ActiveModel = model.into();
        
        if let Some(v) = data.material_name { active.material_name = sea_orm::ActiveValue::Set(v); }
        if let Some(v) = data.category_id { active.category_id = sea_orm::ActiveValue::Set(v); }
        if let Some(v) = data.description { active.description = sea_orm::ActiveValue::Set(Some(v)); }
        if let Some(v) = data.status { active.status = sea_orm::ActiveValue::Set(v); }
        active.update_time = sea_orm::ActiveValue::Set(chrono::Utc::now());

        active.update(db).await.map_err(|e| {
            tracing::error!("更新品种失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = MaterialRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    /// 删除品种
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = MaterialRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("品种不存在".to_string()))?;

        // TODO: 检查是否被 herb_origin_material 引用

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除品种失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 获取详情 (含关联产地)
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<MaterialResponse, ApiError> {
        let model = MaterialRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("品种不存在".to_string()))?;

        let resp: MaterialResponse = model.into();
        // TODO: 查询关联产地
        // resp.origins = OriginMaterialService::find_origins_by_material(db, id).await?;
        
        Ok(resp)
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: MaterialQueryParams,
    ) -> Result<crate::herb::common::PageResponse<MaterialResponse>, ApiError> {
        let (items, total) = MaterialRepository::find_page(
            db,
            params.page.page,
            params.page.page_size.min(100),
            params.category_id,
            params.status,
            params.keyword.as_deref(),
        ).await?;

        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::herb::common::PageResponse::new(list, total, params.page))
    }

    /// 获取全部选项
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<MaterialOptionResponse>, ApiError> {
        let items = MaterialRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}