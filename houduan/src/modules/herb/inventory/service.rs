//! 库存业务逻辑层

use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait};
use crate::shared::{is_unique_violation, money, validation, ApiError};
use crate::modules::herb::inventory::{entity, repository::InventoryRepository, model::*};
use crate::modules::herb::lookup;

/// 库存允许的状态：0=正常, 1=预警, 2=缺货
const INVENTORY_STATUSES: &[i32] = &[0, 1, 2];

pub struct InventoryService;

impl InventoryService {
    /// 创建库存记录
    ///
    /// 日期解析失败返回 400，不再静默变成 NULL；数量、单价与状态均做范围校验。
    pub async fn create(db: &DatabaseConnection, data: CreateInventoryRequest) -> Result<InventoryResponse, ApiError> {
        let batch_no = data.batch_no.trim().to_string();
        let unit = data.unit.trim().to_string();
        let quantity = money::round_quantity(data.quantity);
        let available_quantity = money::round_quantity(data.available_quantity);
        let unit_price = money::round_unit_price(data.unit_price);

        validation::require_positive_id("药材 ID", data.material_id)?;
        validation::require_text("批次号", &batch_no, 50)?;
        Self::validate_quantities(quantity, available_quantity, unit_price)?;
        validation::require_text("单位", &unit, 20)?;
        validation::optional_max_len("库位", data.location.as_deref(), 100)?;
        validation::require_enum("库存状态", data.status, INVENTORY_STATUSES)?;

        let in_date = validation::parse_optional_datetime("入库日期", data.in_date.as_deref())?;
        let expiry_date = validation::parse_optional_date("有效期至", data.expiry_date.as_deref())?;
        if let (Some(in_date), Some(expiry_date)) = (in_date, expiry_date) {
            if expiry_date < in_date.date_naive() {
                return Err(ApiError::BadRequest("有效期至不能早于入库日期".to_string()));
            }
        }

        // 检查同一药材同一批次是否已存在
        if InventoryRepository::find_by_material_and_batch(db, data.material_id, &batch_no).await?.is_some() {
            return Err(ApiError::BadRequest("该药材该批次库存已存在".to_string()));
        }

        let now = chrono::Utc::now();
        let active_model = entity::ActiveModel {
            material_id: sea_orm::ActiveValue::Set(data.material_id),
            batch_no: sea_orm::ActiveValue::Set(batch_no),
            quantity: sea_orm::ActiveValue::Set(quantity),
            available_quantity: sea_orm::ActiveValue::Set(available_quantity),
            unit: sea_orm::ActiveValue::Set(unit),
            unit_price: sea_orm::ActiveValue::Set(unit_price),
            in_date: sea_orm::ActiveValue::Set(in_date),
            expiry_date: sea_orm::ActiveValue::Set(expiry_date),
            location: sea_orm::ActiveValue::Set(validation::normalize_optional(data.location)),
            status: sea_orm::ActiveValue::Set(data.status),
            create_time: sea_orm::ActiveValue::Set(now),
            update_time: sea_orm::ActiveValue::Set(now),
            ..Default::default()
        };

        let result = entity::Entity::insert(active_model)
            .exec(db)
            .await
            .map_err(|e| {
                // 并发创建时预检查可能失效，最终由唯一索引兜底
                if is_unique_violation(&e) {
                    return ApiError::BadRequest("该药材该批次库存已存在".to_string());
                }
                tracing::error!("创建库存记录失败: {:?}", e);
                ApiError::Internal("服务器内部错误".to_string())
            })?;

        let model = InventoryRepository::find_by_id(db, result.last_insert_id).await?
            .ok_or_else(|| ApiError::Internal("创建后查询失败".to_string()))?;

        Self::to_response(db, model).await
    }

    /// 更新库存
    ///
    /// 修改药材/批次组合时重新做唯一性校验；日期非法直接返回 400。
    pub async fn update(db: &DatabaseConnection, id: i32, data: UpdateInventoryRequest) -> Result<InventoryResponse, ApiError> {
        let mut model = InventoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("库存记录不存在".to_string()))?;

        let UpdateInventoryRequest {
            material_id,
            batch_no,
            quantity,
            available_quantity,
            unit,
            unit_price,
            in_date,
            expiry_date,
            location,
            status,
        } = data;

        let material_id = material_id.unwrap_or(model.material_id);
        let batch_no = match batch_no {
            Some(v) => v.trim().to_string(),
            None => model.batch_no.clone(),
        };
        let quantity = quantity.map(money::round_quantity).unwrap_or(model.quantity);
        let available_quantity = available_quantity
            .map(money::round_quantity)
            .unwrap_or(model.available_quantity);
        let unit_price = unit_price
            .map(money::round_unit_price)
            .unwrap_or(model.unit_price);
        let unit = unit.map(|v| v.trim().to_string());
        let location = location.map(|v| validation::normalize_optional(Some(v)));

        validation::require_positive_id("药材 ID", material_id)?;
        validation::require_text("批次号", &batch_no, 50)?;
        Self::validate_quantities(quantity, available_quantity, unit_price)?;
        if let Some(unit) = &unit {
            validation::require_text("单位", unit, 20)?;
        }
        if let Some(location) = &location {
            validation::optional_max_len("库位", location.as_deref(), 100)?;
        }
        if let Some(status) = status {
            validation::require_enum("库存状态", status, INVENTORY_STATUSES)?;
        }

        let in_date = match in_date {
            Some(v) => validation::parse_optional_datetime("入库日期", Some(&v))?,
            None => model.in_date,
        };
        let expiry_date = match expiry_date {
            Some(v) => validation::parse_optional_date("有效期至", Some(&v))?,
            None => model.expiry_date,
        };
        if let (Some(in_date), Some(expiry_date)) = (in_date, expiry_date) {
            if expiry_date < in_date.date_naive() {
                return Err(ApiError::BadRequest("有效期至不能早于入库日期".to_string()));
            }
        }

        // 药材或批次发生变化时，重新校验 (material_id, batch_no) 唯一性
        if material_id != model.material_id || batch_no != model.batch_no {
            if let Some(existing) = InventoryRepository::find_by_material_and_batch(db, material_id, &batch_no).await? {
                if existing.id != id {
                    return Err(ApiError::BadRequest("该药材该批次库存已存在".to_string()));
                }
            }
        }

        model.material_id = material_id;
        model.batch_no = batch_no;
        model.quantity = quantity;
        model.available_quantity = available_quantity;
        if let Some(unit) = unit { model.unit = unit; }
        model.unit_price = unit_price;
        model.in_date = in_date;
        model.expiry_date = expiry_date;
        if let Some(location) = location { model.location = location; }
        if let Some(status) = status { model.status = status; }

        // 注意：From<Model> for ActiveModel 把所有字段标记为 Unchanged，
        // 直接 update 只会写入 update_time，必须显式 Set 每个业务字段。
        let active = entity::ActiveModel {
            id: sea_orm::ActiveValue::Unchanged(model.id),
            material_id: sea_orm::ActiveValue::Set(model.material_id),
            batch_no: sea_orm::ActiveValue::Set(model.batch_no),
            quantity: sea_orm::ActiveValue::Set(model.quantity),
            available_quantity: sea_orm::ActiveValue::Set(model.available_quantity),
            unit: sea_orm::ActiveValue::Set(model.unit),
            unit_price: sea_orm::ActiveValue::Set(model.unit_price),
            in_date: sea_orm::ActiveValue::Set(model.in_date),
            expiry_date: sea_orm::ActiveValue::Set(model.expiry_date),
            location: sea_orm::ActiveValue::Set(model.location),
            status: sea_orm::ActiveValue::Set(model.status),
            create_time: sea_orm::ActiveValue::Unchanged(model.create_time),
            update_time: sea_orm::ActiveValue::Set(chrono::Utc::now()),
        };

        active.update(db).await.map_err(|e| {
            // 并发更新时唯一性预检查可能失效，最终由唯一索引兜底
            if is_unique_violation(&e) {
                return ApiError::BadRequest("该药材该批次库存已存在".to_string());
            }
            tracing::error!("更新库存记录失败: {:?}", e);
            ApiError::Internal("服务器内部错误".to_string())
        })?;

        let updated = InventoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::Internal("更新后查询失败".to_string()))?;

        Self::to_response(db, updated).await
    }

    /// 数量与单价校验（创建/更新共用）
    fn validate_quantities(
        quantity: rust_decimal::Decimal,
        available_quantity: rust_decimal::Decimal,
        unit_price: rust_decimal::Decimal,
    ) -> Result<(), ApiError> {
        validation::require_non_negative("库存数量", quantity)?;
        validation::require_max_decimal("库存数量", quantity, money::max_quantity())?;
        validation::require_non_negative("可用数量", available_quantity)?;
        validation::require_max_decimal("可用数量", available_quantity, money::max_quantity())?;
        if available_quantity > quantity {
            return Err(ApiError::BadRequest("可用数量不能大于库存数量".to_string()));
        }
        validation::require_non_negative("单价", unit_price)?;
        validation::require_max_decimal("单价", unit_price, money::max_unit_price())?;
        Ok(())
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

    /// 将库存实体转换为响应，并回填药材名称
    async fn to_response(
        db: &DatabaseConnection,
        model: crate::modules::herb::inventory::entity::Model,
    ) -> Result<InventoryResponse, ApiError> {
        let mut response: InventoryResponse = model.into();
        let names = lookup::material_name_map(db, &[response.material_id]).await?;
        response.material_name = names.get(&response.material_id).cloned();
        Ok(response)
    }

    /// 获取详情
    pub async fn get_by_id(db: &DatabaseConnection, id: i32) -> Result<InventoryResponse, ApiError> {
        let model = InventoryRepository::find_by_id(db, id).await?
            .ok_or_else(|| ApiError::NotFound("库存记录不存在".to_string()))?;
        Self::to_response(db, model).await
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

        let material_ids: Vec<i32> = items.iter().map(|item| item.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        let list = items
            .into_iter()
            .map(|item| {
                let material_id = item.material_id;
                let mut response: InventoryResponse = item.into();
                response.material_name = names.get(&material_id).cloned();
                response
            })
            .collect();

        Ok(crate::shared::PageResponse::new(list, total, params.page_params()))
    }

    /// 获取全部 (下拉选项)
    pub async fn all_options(db: &DatabaseConnection) -> Result<Vec<InventoryOptionResponse>, ApiError> {
        let items = InventoryRepository::find_all(db).await?;
        Ok(items.into_iter().map(Into::into).collect())
    }
}
