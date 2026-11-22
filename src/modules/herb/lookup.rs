//! 业务列表名称回填
//!
//! 各业务表只保存逻辑外键 ID，列表页需要展示名称。这里集中提供
//! 按 ID 批量查询名称的方法，避免在每个 service 里重复写查询与映射。
//!
//! 约定：
//! - 传入空 ID 列表时直接返回空 Map，不发起 SQL；
//! - 查不到的 ID 不放入 Map，由调用方决定展示“未登记”还是 `#ID`。

use std::collections::{BTreeSet, HashMap};

use sea_orm::{ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter};

use crate::modules::herb::{customer, material, origin, supplier};

/// 去重并保持稳定顺序
fn unique_ids(ids: &[i32]) -> Vec<i32> {
    ids.iter()
        .copied()
        .filter(|id| *id > 0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// 批量查询药材名称：material_id -> material_name
pub async fn material_name_map(
    db: &DatabaseConnection,
    ids: &[i32],
) -> Result<HashMap<i32, String>, DbErr> {
    let ids = unique_ids(ids);
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let models = material::entity::Entity::find()
        .filter(material::entity::Column::Id.is_in(ids))
        .all(db)
        .await?;

    Ok(models
        .into_iter()
        .map(|m| (m.id, m.material_name))
        .collect())
}

/// 批量查询供应商名称：supplier_id -> supplier_name
pub async fn supplier_name_map(
    db: &DatabaseConnection,
    ids: &[i32],
) -> Result<HashMap<i32, String>, DbErr> {
    let ids = unique_ids(ids);
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let models = supplier::entity::Entity::find()
        .filter(supplier::entity::Column::Id.is_in(ids))
        .all(db)
        .await?;

    Ok(models
        .into_iter()
        .map(|m| (m.id, m.supplier_name))
        .collect())
}

/// 批量查询客户名称：customer_id -> customer_name
pub async fn customer_name_map(
    db: &DatabaseConnection,
    ids: &[i32],
) -> Result<HashMap<i32, String>, DbErr> {
    let ids = unique_ids(ids);
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let models = customer::entity::Entity::find()
        .filter(customer::entity::Column::Id.is_in(ids))
        .all(db)
        .await?;

    Ok(models
        .into_iter()
        .map(|m| (m.id, m.customer_name))
        .collect())
}

/// 批量查询产地名称：origin_id -> origin_name
pub async fn origin_name_map(
    db: &DatabaseConnection,
    ids: &[i32],
) -> Result<HashMap<i32, String>, DbErr> {
    let ids = unique_ids(ids);
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let models = origin::entity::Entity::find()
        .filter(origin::entity::Column::Id.is_in(ids))
        .all(db)
        .await?;

    Ok(models
        .into_iter()
        .map(|m| (m.id, m.origin_name))
        .collect())
}

/// 按药材编码批量查询名称：material_code -> material_name
pub async fn material_name_by_code_map(
    db: &DatabaseConnection,
    codes: &[String],
) -> Result<HashMap<String, String>, DbErr> {
    let codes = codes
        .iter()
        .filter(|code| !code.trim().is_empty())
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    if codes.is_empty() {
        return Ok(HashMap::new());
    }

    let models = material::entity::Entity::find()
        .filter(material::entity::Column::MaterialCode.is_in(codes))
        .all(db)
        .await?;

    Ok(models
        .into_iter()
        .map(|m| (m.material_code, m.material_name))
        .collect())
}

/// 按名称关键词查询药材 ID，用于列表的“名称模糊搜索”
pub async fn material_ids_by_name(
    db: &DatabaseConnection,
    keyword: &str,
) -> Result<Vec<i32>, DbErr> {
    let keyword = keyword.trim();
    if keyword.is_empty() {
        return Ok(Vec::new());
    }

    let models = material::entity::Entity::find()
        .filter(material::entity::Column::MaterialName.contains(keyword))
        .all(db)
        .await?;

    Ok(models.into_iter().map(|m| m.id).collect())
}
