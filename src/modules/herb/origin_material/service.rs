//! 产地-品种关联业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, Set};
use crate::interceptors::ApiError;
use crate::herb::herb_origin_material::{entity, repository::OriginMaterialRepository, model::*};
use crate::herb::herb_origin::repository::OriginRepository;
use crate::herb::herb_material::repository::MaterialRepository;

pub struct OriginMaterialService;

impl OriginMaterialService {
    /// 创建单条关联
    pub async fn create(db: &DatabaseConnection, data: CreateOriginMaterialRequest) -> Result<OriginMaterialResponse, ApiError> {
        // 校验产地存在
        OriginRepository::find_by_id(db, data.origin_id).await?
            .ok_or_else(|| ApiError::BadRequest("产地不存在".to_string()))?;
        
        // 校验品种存在
        MaterialRepository::find_by_id(db, data.material_id).await?
            .ok_or_else(|| ApiError::BadRequest("品种不存在".to_string()))?;

        // 校验唯一性
        if OriginMaterialRepository::exists(db, data.origin_id, data.material_id).await? {
            return Err(ApiError::BadRequest("该关联已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            origin_id: Set(data.origin_id),
            material_id: Set(data.material_id),
            create_time: Set(now),
            update_time: Set(now),
            ..Default::default()
        };

        let result = active_model.insert(db).await.map_err(|e| {
            tracing::error!("创建关联失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        OriginMaterialRepository::find_by_id(db, result.id).await?
            .map(Into::into)
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))
    }

    /// 批量关联 (一个品种关联多个产地)
    pub async fn batch_link(db: &DatabaseConnection, data: BatchLinkRequest) -> Result<Vec<OriginMaterialResponse>, ApiError> {
        // 校验品种存在
        MaterialRepository::find_by_id(db, data.material_id).await?
            .ok_or_else(|| ApiError::BadRequest("品种不存在".to_string()))?;

        // 校验所有产地存在
        for &oid in &data.origin_ids {
            OriginRepository::find_by_id(db, oid).await?
                .ok_or_else(|| ApiError::BadRequest(format!("产地 ID {} 不存在", oid)))?;
        }

        let now = chrono::Utc::now();
        let mut to_insert = Vec::new();

        for oid in data.origin_ids {
            // 跳过已存在的
            if OriginMaterialRepository::exists(db, oid, data.material_id).await? {
                continue;
            }
            to_insert.push(entity::ActiveModel {
                origin_id: Set(oid),
                material_id: Set(data.material_id),
                create_time: Set(now),
                update_time: Set(now),
                ..Default::default()
            });
        }

        if !to_insert.is_empty() {
            // 批量插入
            entity::Entity::insert_many(to_insert).exec(db).await.map_err(|e| {
                tracing::error!("批量关联失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;
        }

        // 返回最新的关联列表
        let items = OriginMaterialRepository::find_by_material(db, data.material_id, 1, 100).await?.0;
        Ok(items.into_iter().map(Into::into).collect())
    }

    /// 批量解除
    pub async fn batch_unlink(db: &DatabaseConnection, data: BatchUnlinkRequest) -> Result<(), ApiError> {
        if data.origin_ids.is_empty() {
            return Ok(());
        }
        
        OriginMaterialRepository::batch_delete(db, &data.origin_ids).await.map_err(|e| {
            tracing::error!("批量解除失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        Ok(())
    }

    /// 删除单条关联
    pub async fn delete(db: &DatabaseConnection, origin_id: i32, material_id: i32) -> Result<(), ApiError> {
        let affected = OriginMaterialRepository::delete_by_origin_material(db, origin_id, material_id).await.map_err(|e| {
            tracing::error!("删除关联失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        if affected == 0 {
            return Err(ApiError::NotFound("关联不存在".to_string()));
        }
        Ok(())
    }

    /// 按产地查询关联的品种
    pub async fn list_by_origin(
        db: &DatabaseConnection,
        origin_id: i32,
        page: u64,
        page_size: u64,
    ) -> Result<crate::herb::common::PageResponse<OriginMaterialResponse>, ApiError> {
        let (items, total) = OriginMaterialRepository::find_by_origin(db, origin_id, page, page_size.min(100)).await?;
        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::herb::common::PageResponse::new(
            list, 
            total, 
            crate::herb::common::PageParams { page, page_size }
        ))
    }

    /// 按品种查询关联的产地
    pub async fn list_by_material(
        db: &DatabaseConnection,
        material_id: i32,
        page: u64,
        page_size: u64,
    ) -> Result<crate::herb::common::PageResponse<OriginMaterialResponse>, ApiError> {
        let (items, total) = OriginMaterialRepository::find_by_material(db, material_id, page, page_size.min(100)).await?;
        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::herb::common::PageResponse::new(
            list, 
            total, 
            crate::herb::common::PageParams { page, page_size }
        ))
    }

    /// 获取品种关联的产地详情 (用于品种详情页)
    pub async fn get_origins_by_material(
        db: &DatabaseConnection,
        material_id: i32,
    ) -> Result<MaterialWithOriginsResponse, ApiError> {
        let material = MaterialRepository::find_by_id(db, material_id).await?
            .ok_or_else(|| ApiError::NotFound("品种不存在".to_string()))?;
        
        let origin_ids = OriginMaterialRepository::find_origin_ids_by_material(db, material_id).await?;
        let mut origins = Vec::new();
        
        for oid in origin_ids {
            if let Some(origin) = OriginRepository::find_by_id(db, oid).await? {
                origins.push(origin.into());
            }
        }

        Ok(MaterialWithOriginsResponse {
            id: material.id,
            material_code: material.material_code,
            material_name: material.material_name,
            category_id: material.category_id,
            origins,
        })
    }

    /// 获取产地关联的品种详情 (用于产地详情页)
    pub async fn get_materials_by_origin(
        db: &DatabaseConnection,
        origin_id: i32,
    ) -> Result<OriginWithMaterialsResponse, ApiError> {
        let origin = OriginRepository::find_by_id(db, origin_id).await?
            .ok_or_else(|| ApiError::NotFound("产地不存在".to_string()))?;
        
        let material_ids = OriginMaterialRepository::find_material_ids_by_origin(db, origin_id).await?;
        let mut materials = Vec::new();
        
        for mid in material_ids {
            if let Some(material) = MaterialRepository::find_by_id(db, mid).await? {
                materials.push(material.into());
            }
        }

        Ok(OriginWithMaterialsResponse {
            id: origin.id,
            origin_code: origin.origin_code,
            origin_name: origin.origin_name,
            province: origin.province,
            materials,
        })
    }
}