//! 质量检验业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::ApiError;
use crate::modules::herb::quality::{entity, repository::QualityRepository, model::*};

pub struct QualityService;

impl QualityService {
    /// 创建质量检验记录
    pub async fn create(db: &DatabaseConnection, data: CreateQualityInspectionRequest) -> Result<QualityInspectionResponse, ApiError> {
        // 检查单号唯一性
        if QualityRepository::find_by_code(db, &data.inspection_code).await?.is_some() {
            return Err(ApiError::BadRequest("检验单号已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            inspection_code: sea_orm::ActiveValue::Set(data.inspection_code),
            material_id: sea_orm::ActiveValue::Set(data.material_id),
            batch_no: sea_orm::ActiveValue::Set(data.batch_no),
            inspection_item: sea_orm::ActiveValue::Set(data.inspection_item),
            result: sea_orm::ActiveValue::Set(data.result),
            qualified: sea_orm::ActiveValue::Set(data.qualified),
            inspector: sea_orm::ActiveValue::Set(data.inspector),
            inspection_date: sea_orm::ActiveValue::Set(
                data.inspection_date.as_deref()
                    .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                    .map(|dt| dt.with_timezone(&chrono::Utc))
            ),
            certificate_no: sea_orm::ActiveValue::Set(data.certificate_no),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("创建质量检验记录失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = QualityRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Ok(model.into())
    }

    /// 更新质量检验
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateQualityInspectionRequest) -> Result<QualityInspectionResponse, ApiError> {
        let mut model = QualityRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("质量检验记录不存在".to_string()))?;

        if let Some(v) = data.batch_no { model.batch_no = v; }
        if let Some(v) = data.inspection_item { model.inspection_item = v; }
        if let Some(v) = data.result { model.result = Some(v); }
        if let Some(v) = data.qualified { model.qualified = v; }
        if let Some(v) = data.inspector { model.inspector = Some(v); }
        if let Some(v) = data.inspection_date {
            model.inspection_date = chrono::DateTime::parse_from_rfc3339(&v)
                .ok()
                .map(|dt| dt.with_timezone(&chrono::Utc));
        }
        if let Some(v) = data.certificate_no { model.certificate_no = Some(v); }

        let mut active: entity::ActiveModel = model.into();
        active.update_time = sea_orm::ActiveValue::Set(chrono::Utc::now());

        active.update(db).await.map_err(|e| {
            tracing::error!("更新质量检验记录失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = QualityRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Ok(updated.into())
    }

    /// 删除质量检验
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        let _ = QualityRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("质量检验记录不存在".to_string()))?;

        entity::Entity::delete_by_id(id)
            .exec(db)
            .await
            .map_err(|e| {
                tracing::error!("删除质量检验记录失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        Ok(())
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<QualityInspectionResponse, ApiError> {
        QualityRepository::find_by_id(db, id).await?
            .map(Into::into)
            .ok_or_else(|| ApiError::NotFound("质量检验记录不存在".to_string()))
    }

    /// 分页列表
    pub async fn list(
        db: &DatabaseConnection,
        params: QualityInspectionQueryParams,
    ) -> Result<crate::shared::PageResponse<QualityInspectionResponse>, ApiError> {
        let (items, total) = QualityRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.material_id,
            params.batch_no.as_deref(),
            params.qualified,
        ).await?;

        let list = items.into_iter().map(Into::into).collect();
        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<QualityInspectionOptionResponse>, ApiError> {
        let items = QualityRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}
