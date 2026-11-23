//! 药材基本信息扩展业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::ApiError;
use crate::modules::herb::lookup;
use crate::modules::herb::herb_base::{entity, repository::HerbBaseRepository, model::*};

pub struct HerbBaseService;

impl HerbBaseService {
    /// 创建药材基本信息扩展
    pub async fn create(db: &DatabaseConnection, data: CreateHerbBaseRequest) -> Result<HerbBaseResponse, ApiError> {
        // 检查编码唯一性
        if HerbBaseRepository::find_by_code(db, &data.material_code).await?.is_some() {
            return Err(ApiError::BadRequest("药材编码已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            material_code: sea_orm::ActiveValue::Set(data.material_code),
            latin_name: sea_orm::ActiveValue::Set(data.latin_name),
            source_part: sea_orm::ActiveValue::Set(data.source_part),
            xing: sea_orm::ActiveValue::Set(data.xing),
            wei: sea_orm::ActiveValue::Set(data.wei),
            meridian: sea_orm::ActiveValue::Set(data.meridian),
            efficacy: sea_orm::ActiveValue::Set(data.efficacy),
            indication: sea_orm::ActiveValue::Set(data.indication),
            usage_dosage: sea_orm::ActiveValue::Set(data.usage_dosage),
            contraindication: sea_orm::ActiveValue::Set(data.contraindication),
            image_url: sea_orm::ActiveValue::Set(data.image_url),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建药材基本信息失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = HerbBaseRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Self::to_response(db, model).await
    }

    /// 更新药材基本信息
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateHerbBaseRequest) -> Result<HerbBaseResponse, ApiError> {
        let mut model = HerbBaseRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("药材基本信息不存在".to_string()))?;

        if let Some(v) = data.latin_name { model.latin_name = Some(v); }
        if let Some(v) = data.source_part { model.source_part = Some(v); }
        if let Some(v) = data.xing { model.xing = Some(v); }
        if let Some(v) = data.wei { model.wei = Some(v); }
        if let Some(v) = data.meridian { model.meridian = Some(v); }
        if let Some(v) = data.efficacy { model.efficacy = Some(v); }
        if let Some(v) = data.indication { model.indication = Some(v); }
        if let Some(v) = data.usage_dosage { model.usage_dosage = Some(v); }
        if let Some(v) = data.contraindication { model.contraindication = Some(v); }
        if let Some(v) = data.image_url { model.image_url = Some(v); }

        // From<Model> 得到的 ActiveModel 字段均为 Unchanged，需显式 Set 业务字段
        let active = entity::ActiveModel {
            id: sea_orm::ActiveValue::Unchanged(model.id),
            material_code: sea_orm::ActiveValue::Set(model.material_code),
            latin_name: sea_orm::ActiveValue::Set(model.latin_name),
            source_part: sea_orm::ActiveValue::Set(model.source_part),
            xing: sea_orm::ActiveValue::Set(model.xing),
            wei: sea_orm::ActiveValue::Set(model.wei),
            meridian: sea_orm::ActiveValue::Set(model.meridian),
            efficacy: sea_orm::ActiveValue::Set(model.efficacy),
            indication: sea_orm::ActiveValue::Set(model.indication),
            usage_dosage: sea_orm::ActiveValue::Set(model.usage_dosage),
            contraindication: sea_orm::ActiveValue::Set(model.contraindication),
            image_url: sea_orm::ActiveValue::Set(model.image_url),
            create_time: sea_orm::ActiveValue::Unchanged(model.create_time),
            update_time: sea_orm::ActiveValue::Set(chrono::Utc::now()),
        };

        active.update(db).await.map_err(|e| {
            tracing::error!("更新药材基本信息失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = HerbBaseRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Self::to_response(db, updated).await
    }

    /// 删除药材基本信息
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = HerbBaseRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("药材基本信息不存在".to_string()))?;

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除药材基本信息失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 将扩展实体转换为响应，并按药材编码回填名称
    async fn to_response(
        db: &DatabaseConnection,
        model: crate::modules::herb::herb_base::entity::Model,
    ) -> Result<HerbBaseResponse, ApiError> {
        let material_code = model.material_code.clone();
        let names =
            lookup::material_name_by_code_map(db, std::slice::from_ref(&material_code)).await?;
        let mut response: HerbBaseResponse = model.into();
        response.material_name = names.get(&material_code).cloned();
        Ok(response)
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<HerbBaseResponse, ApiError> {
        let model = HerbBaseRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("药材基本信息不存在".to_string()))?;
        Self::to_response(db, model).await
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: HerbBaseQueryParams,
    ) -> Result<crate::shared::PageResponse<HerbBaseResponse>, ApiError> {
        let (items, total) = HerbBaseRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
        ).await?;

        let codes: Vec<String> = items.iter().map(|item| item.material_code.clone()).collect();
        let names = lookup::material_name_by_code_map(db, &codes).await?;
        let list = items
            .into_iter()
            .map(|item| {
                let material_code = item.material_code.clone();
                let mut response: HerbBaseResponse = item.into();
                response.material_name = names.get(&material_code).cloned();
                response
            })
            .collect();

        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<HerbBaseOptionResponse>, ApiError> {
        let items = HerbBaseRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}
