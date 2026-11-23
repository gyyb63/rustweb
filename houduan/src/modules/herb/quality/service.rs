//! 质量检验业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::{is_unique_violation, validation, ApiError};
use crate::modules::herb::lookup;
use crate::modules::herb::quality::{entity, repository::QualityRepository, model::*};

/// 检验结论允许的取值：0=不合格, 1=合格
const QUALIFIED_VALUES: &[i32] = &[0, 1];

pub struct QualityService;

impl QualityService {
    /// 创建质量检验记录
    ///
    /// 检验日期解析失败返回 400，不再静默变成 NULL；单号、批次号、检验项目等字段做长度校验。
    pub async fn create(db: &DatabaseConnection, data: CreateQualityInspectionRequest) -> Result<QualityInspectionResponse, ApiError> {
        let inspection_code = data.inspection_code.trim().to_string();
        let batch_no = data.batch_no.trim().to_string();
        let inspection_item = data.inspection_item.trim().to_string();
        let inspection_date = validation::parse_optional_datetime("检验日期", data.inspection_date.as_deref())?;

        validation::require_text("检验单号", &inspection_code, 30)?;
        validation::require_positive_id("药材 ID", data.material_id)?;
        validation::require_text("批次号", &batch_no, 50)?;
        validation::require_text("检验项目", &inspection_item, 100)?;
        validation::require_enum("是否合格", data.qualified, QUALIFIED_VALUES)?;
        validation::optional_max_len("检验结果", data.result.as_deref(), 200)?;
        validation::optional_max_len("检验人", data.inspector.as_deref(), 50)?;
        validation::optional_max_len("检验证书编号", data.certificate_no.as_deref(), 100)?;

        // 检查单号唯一性
        if QualityRepository::find_by_code(db, &inspection_code).await?.is_some() {
            return Err(ApiError::BadRequest("检验单号已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            inspection_code: sea_orm::ActiveValue::Set(inspection_code),
            material_id: sea_orm::ActiveValue::Set(data.material_id),
            batch_no: sea_orm::ActiveValue::Set(batch_no),
            inspection_item: sea_orm::ActiveValue::Set(inspection_item),
            result: sea_orm::ActiveValue::Set(validation::normalize_optional(data.result)),
            qualified: sea_orm::ActiveValue::Set(data.qualified),
            inspector: sea_orm::ActiveValue::Set(validation::normalize_optional(data.inspector)),
            inspection_date: sea_orm::ActiveValue::Set(inspection_date),
            certificate_no: sea_orm::ActiveValue::Set(validation::normalize_optional(data.certificate_no)),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                // 并发创建时单号预检查可能失效，最终由唯一索引兜底
                if is_unique_violation(&e) {
                    return ApiError::BadRequest("检验单号已存在".to_string());
                }
                tracing::error!("创建质量检验记录失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = QualityRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Self::to_response(db, model).await
    }

    /// 更新质量检验
    ///
    /// 检验日期非法返回 400；传空字符串表示清空日期。
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateQualityInspectionRequest) -> Result<QualityInspectionResponse, ApiError> {
        let mut model = QualityRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("质量检验记录不存在".to_string()))?;

        let UpdateQualityInspectionRequest {
            batch_no,
            inspection_item,
            result,
            qualified,
            inspector,
            inspection_date,
            certificate_no,
        } = data;

        if let Some(batch_no) = &batch_no {
            validation::require_text("批次号", batch_no, 50)?;
        }
        if let Some(inspection_item) = &inspection_item {
            validation::require_text("检验项目", inspection_item, 100)?;
        }
        if let Some(qualified) = qualified {
            validation::require_enum("是否合格", qualified, QUALIFIED_VALUES)?;
        }
        validation::optional_max_len("检验结果", result.as_deref(), 200)?;
        validation::optional_max_len("检验人", inspector.as_deref(), 50)?;
        validation::optional_max_len("检验证书编号", certificate_no.as_deref(), 100)?;

        let inspection_date = match inspection_date {
            Some(v) => validation::parse_optional_datetime("检验日期", Some(&v))?,
            None => model.inspection_date,
        };

        if let Some(v) = batch_no { model.batch_no = v.trim().to_string(); }
        if let Some(v) = inspection_item { model.inspection_item = v.trim().to_string(); }
        if let Some(v) = result { model.result = validation::normalize_optional(Some(v)); }
        if let Some(v) = qualified { model.qualified = v; }
        if let Some(v) = inspector { model.inspector = validation::normalize_optional(Some(v)); }
        model.inspection_date = inspection_date;
        if let Some(v) = certificate_no { model.certificate_no = validation::normalize_optional(Some(v)); }

        // From<Model> 得到的 ActiveModel 字段均为 Unchanged，需显式 Set 业务字段
        let active = entity::ActiveModel {
            id: sea_orm::ActiveValue::Unchanged(model.id),
            inspection_code: sea_orm::ActiveValue::Set(model.inspection_code),
            material_id: sea_orm::ActiveValue::Set(model.material_id),
            batch_no: sea_orm::ActiveValue::Set(model.batch_no),
            inspection_item: sea_orm::ActiveValue::Set(model.inspection_item),
            result: sea_orm::ActiveValue::Set(model.result),
            qualified: sea_orm::ActiveValue::Set(model.qualified),
            inspector: sea_orm::ActiveValue::Set(model.inspector),
            inspection_date: sea_orm::ActiveValue::Set(model.inspection_date),
            certificate_no: sea_orm::ActiveValue::Set(model.certificate_no),
            create_time: sea_orm::ActiveValue::Unchanged(model.create_time),
            update_time: sea_orm::ActiveValue::Set(chrono::Utc::now()),
        };

        active.update(db).await.map_err(|e| {
            tracing::error!("更新质量检验记录失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = QualityRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Self::to_response(db, updated).await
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

    /// 将检验实体转换为响应，并回填药材名称
    async fn to_response(
        db: &DatabaseConnection,
        model: crate::modules::herb::quality::entity::Model,
    ) -> Result<QualityInspectionResponse, ApiError> {
        let mut response: QualityInspectionResponse = model.into();
        let names = lookup::material_name_map(db, &[response.material_id]).await?;
        response.material_name = names.get(&response.material_id).cloned();
        Ok(response)
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<QualityInspectionResponse, ApiError> {
        let model = QualityRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("质量检验记录不存在".to_string()))?;
        Self::to_response(db, model).await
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

        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        let list = items
            .into_iter()
            .map(|item| {
                let material_id = item.material_id;
                let mut response: QualityInspectionResponse = item.into();
                response.material_name = names.get(&material_id).cloned();
                response
            })
            .collect();

        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<QualityInspectionOptionResponse>, ApiError> {
        let items = QualityRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}
