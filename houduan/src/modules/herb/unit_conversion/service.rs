//! 单位换算规则业务逻辑层

use std::collections::HashMap;
use std::str::FromStr;

use chrono::Utc;
use rust_decimal::Decimal;
use sea_orm::DatabaseConnection;

use crate::modules::herb::lookup;
use crate::modules::herb::unit_conversion::entity;
use crate::modules::herb::unit_conversion::model::*;
use crate::modules::herb::unit_conversion::repository::UnitConversionRepository;
use crate::shared::{is_unique_violation, validation, ApiError, PageResponse};

/// decimal(20,10) 允许的最大换算系数
fn max_factor() -> Decimal {
    Decimal::from_str("9999999999.9999999999").expect("常量应为合法小数")
}

pub struct UnitConversionService;

impl UnitConversionService {
    /// 分页查询换算规则
    pub async fn list(
        db: &DatabaseConnection,
        params: UnitConversionQueryParams,
    ) -> Result<PageResponse<UnitConversionResponse>, ApiError> {
        if let Some(material_id) = params.material_id {
            if material_id < 0 {
                return Err(ApiError::BadRequest("药材 ID 不能为负数".to_string()));
            }
        }

        let (models, total) = UnitConversionRepository::find_page(
            db,
            params.page,
            params.page_size.min(100),
            params.keyword.as_deref(),
            params.material_id,
        )
        .await?;

        let material_ids: Vec<i32> = models.iter().map(|m| m.material_id).collect();
        let names = lookup::material_name_map(db, &material_ids).await?;
        let list = models
            .into_iter()
            .map(|model| Self::build_response(model, &names))
            .collect();

        Ok(PageResponse::new(list, total, params.page_params()))
    }

    /// 查询单条规则
    pub async fn get_by_id(
        db: &DatabaseConnection,
        id: i32,
    ) -> Result<UnitConversionResponse, ApiError> {
        let model = Self::find_model(db, id).await?;
        let names = lookup::material_name_map(db, std::slice::from_ref(&model.material_id)).await?;
        Ok(Self::build_response(model, &names))
    }

    /// 新建换算规则
    pub async fn create(
        db: &DatabaseConnection,
        data: CreateUnitConversionRequest,
    ) -> Result<UnitConversionResponse, ApiError> {
        Self::validate_fields(
            data.material_id,
            &data.from_unit,
            &data.to_unit,
            data.factor,
            data.remarks.as_deref(),
        )?;
        Self::verify_material(db, data.material_id).await?;

        let now = Utc::now();
        let model = entity::Model {
            id: 0,
            material_id: data.material_id,
            from_unit: data.from_unit.trim().to_string(),
            to_unit: data.to_unit.trim().to_string(),
            factor: data.factor,
            remarks: validation::normalize_optional(data.remarks),
            create_time: now,
            update_time: now,
        };

        let id = match UnitConversionRepository::insert(db, &model).await {
            Ok(id) => id,
            Err(err) if is_unique_violation(&err) => {
                return Err(ApiError::BadRequest(
                    "该药材的来源单位与目标单位组合已存在换算规则".to_string(),
                ));
            }
            Err(err) => return Err(ApiError::from(err)),
        };

        Self::get_by_id(db, id).await
    }

    /// 更新换算规则
    pub async fn update(
        db: &DatabaseConnection,
        id: i32,
        data: UpdateUnitConversionRequest,
    ) -> Result<UnitConversionResponse, ApiError> {
        let mut model = Self::find_model(db, id).await?;

        let material_id = data.material_id.unwrap_or(model.material_id);
        let from_unit = data.from_unit.as_deref().unwrap_or(&model.from_unit);
        let to_unit = data.to_unit.as_deref().unwrap_or(&model.to_unit);
        let factor = data.factor.unwrap_or(model.factor);
        let remarks = match data.remarks {
            Some(value) => validation::normalize_optional(Some(value)),
            None => model.remarks.clone(),
        };
        Self::validate_fields(material_id, from_unit, to_unit, factor, remarks.as_deref())?;
        Self::verify_material(db, material_id).await?;

        model.material_id = material_id;
        model.from_unit = from_unit.trim().to_string();
        model.to_unit = to_unit.trim().to_string();
        model.factor = factor;
        model.remarks = remarks;
        model.update_time = Utc::now();

        match UnitConversionRepository::update(db, &model).await {
            Ok(()) => {}
            Err(err) if is_unique_violation(&err) => {
                return Err(ApiError::BadRequest(
                    "该药材的来源单位与目标单位组合已存在换算规则".to_string(),
                ));
            }
            Err(err) => return Err(ApiError::from(err)),
        }

        Self::get_by_id(db, id).await
    }

    /// 删除换算规则
    pub async fn delete(db: &DatabaseConnection, id: i32) -> Result<(), ApiError> {
        Self::find_model(db, id).await?;
        UnitConversionRepository::delete(db, id).await?;
        Ok(())
    }

    /// 按 ID 查询模型，统一“不存在”错误文案
    async fn find_model(db: &DatabaseConnection, id: i32) -> Result<entity::Model, ApiError> {
        UnitConversionRepository::find_by_id(db, id)
            .await?
            .ok_or_else(|| ApiError::NotFound("换算规则不存在".to_string()))
    }

    /// 字段校验
    fn validate_fields(
        material_id: i32,
        from_unit: &str,
        to_unit: &str,
        factor: Decimal,
        remarks: Option<&str>,
    ) -> Result<(), ApiError> {
        if material_id < 0 {
            return Err(ApiError::BadRequest("药材 ID 不能为负数".to_string()));
        }
        validation::require_text("源单位", from_unit, 20)?;
        validation::require_text("目标单位", to_unit, 20)?;
        validation::require_positive("换算系数", factor)?;
        validation::require_max_decimal("换算系数", factor, max_factor())?;
        validation::optional_max_len("备注", remarks, 200)?;
        Ok(())
    }

    /// 校验药材存在（0 表示全局规则，不需要校验）
    async fn verify_material(db: &DatabaseConnection, material_id: i32) -> Result<(), ApiError> {
        if material_id == 0 {
            return Ok(());
        }
        validation::require_positive_id("药材 ID", material_id)?;
        let names = lookup::material_name_map(db, std::slice::from_ref(&material_id)).await?;
        if !names.contains_key(&material_id) {
            return Err(ApiError::BadRequest(format!(
                "药材 ID {} 不存在",
                material_id
            )));
        }
        Ok(())
    }

    /// 组装响应
    fn build_response(
        model: entity::Model,
        names: &HashMap<i32, String>,
    ) -> UnitConversionResponse {
        let material_name = if model.material_id == 0 {
            "全局规则".to_string()
        } else {
            names
                .get(&model.material_id)
                .cloned()
                .unwrap_or_else(|| format!("药材#{}", model.material_id))
        };
        UnitConversionResponse {
            id: model.id,
            material_id: model.material_id,
            material_name,
            from_unit: model.from_unit,
            to_unit: model.to_unit,
            factor: model.factor,
            remarks: model.remarks,
            create_time: model.create_time.to_rfc3339(),
            update_time: model.update_time.to_rfc3339(),
        }
    }
}
