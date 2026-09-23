use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, DbErr, EntityTrait,
    QueryFilter, QueryOrder, Set,
};
use serde_json::{json, Value};

use crate::error::ApiError;
use crate::utils::sanitize::clean_text;

use super::models::{
    origin::{ActiveModel as OriginActiveModel, Column as OriginColumn, Entity as OriginEntity, Model as Origin},
    origin_material::{Entity as OriginMaterialEntity},
    material::{Entity as MaterialEntity},
};

fn db_err(e: DbErr) -> ApiError {
    ApiError::internal(format!("数据库错误: {e}"))
}

fn origin_to_json(o: &Origin) -> Value {
    json!({
        "id": o.id,
        "origin_code": o.origin_code,
        "origin_name": o.origin_name,
        "province": o.province,
        "location": o.location,
        "climate": o.climate,
        "soil": o.soil,
        "description": o.description,
        "create_time": o.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": o.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
    })
}

async fn check_code_unique(db: &DatabaseConnection, code: &str, exclude_id: Option<i32>) -> Result<(), ApiError> {
    let mut cond = Condition::any().add(super::models::origin::Column::OriginCode.eq(code));
    if let Some(id) = exclude_id {
        cond = cond.add(super::models::origin::Column::Id.ne(id));
    }
    let exists = OriginEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if exists.is_some() {
        return Err(ApiError::conflict("产地编码已存在"));
    }
    Ok(())
}

pub async fn list_origins(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
    keyword: Option<String>,
) -> Result<Value, ApiError> {
    let mut cond = Condition::any();
    if let Some(kw) = keyword {
        if !kw.trim().is_empty() {
            let kw = format!("%{}%", kw.trim());
            cond = cond.add(
                super::models::origin::Column::OriginCode.like(&kw)
                    .or(super::models::origin::Column::OriginName.like(&kw))
            );
        }
    }
    
    let total = OriginEntity::find()
        .filter(cond.clone())
        .count(db)
        .await
        .map_err(db_err)?;
    
    let rows = OriginEntity::find()
        .filter(cond)
        .order_by_asc(super::models::origin::Column::Id)
        .limit(page_size)
        .offset((page.saturating_sub(1)) * page_size)
        .all(db)
        .await
        .map_err(db_err)?;
    
    let items: Vec<Value> = rows.iter().map(|o| json!({
        "id": o.id,
        "origin_code": o.origin_code,
        "origin_name": o.origin_name,
        "province": o.province,
        "location": o.location,
        "climate": o.climate,
        "soil": o.soil,
        "description": o.description,
        "create_time": o.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": o.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
    })).collect();
    
    Ok(json!({
        "items": items,
        "total": total,
        "page": page,
        "pageSize": page_size,
    }))
}

pub async fn create_origin(
    db: &DatabaseConnection,
    origin_code: &str,
    origin_name: &str,
    province: Option<&str>,
    location: Option<&str>,
    climate: Option<&str>,
    soil: Option<&str>,
    description: Option<&str>,
) -> Result<Value, ApiError> {
    let origin_code = clean_text(origin_code, Some(30));
    let origin_name = clean_text(origin_name, Some(50));
    let province = province.map(|s| clean_text(s, Some(50)));
    let location = location.map(|s| clean_text(s, Some(200)));
    let climate = climate.map(|s| clean_text(s, Some(200)));
    let soil = soil.map(|s| clean_text(s, Some(200)));
    let description = description.map(|s| clean_text(s, Some(200)));

    let mut cond = Condition::any().add(super::models::origin::Column::OriginCode.eq(&origin_code));
    let exists = OriginEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if exists.is_some() {
        return Err(ApiError::conflict("产地编码已存在"));
    }

    let ts = chrono::Utc::now().naive_utc();
    let am = super::models::origin::ActiveModel {
        origin_code: Set(origin_code),
        origin_name: Set(origin_name),
        province: Set(province),
        location: Set(location),
        climate: Set(climate),
        soil: Set(soil),
        description: Set(description),
        create_time: Set(chrono::Utc::now().naive_utc()),
        update_time: Set(chrono::Utc::now().naive_utc()),
        ..Default::default()
    };
    let origin = am.insert(db).await.map_err(db_err)?;
    Ok(json!({
        "id": origin.id,
        "origin_code": origin.origin_code,
        "origin_name": origin.origin_name,
        "province": origin.province,
        "location": origin.location,
        "climate": origin.climate,
        "soil": origin.soil,
        "description": origin.description,
        "create_time": origin.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": origin.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
    }))
}

pub async fn update_origin(
    db: &DatabaseConnection,
    origin_id: i32,
    origin_code: Option<String>,
    origin_name: Option<String>,
    province: Option<String>,
    location: Option<String>,
    climate: Option<String>,
    soil: Option<String>,
    description: Option<String>,
) -> Result<Value, ApiError> {
    let origin = OriginEntity::find_by_id(origin_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("产地不存在"))?;

    let mut am: OriginActiveModel = origin.clone().into();

    if let Some(code) = origin_code {
        let code = clean_text(&code, Some(30));
        if code != origin.origin_code {
            let mut cond = Condition::any().add(super::models::origin::Column::OriginCode.eq(&code));
            cond = cond.add(super::models::origin::Column::Id.ne(origin_id));
            let exists = OriginEntity::find().filter(cond).one(db).await.map_err(db_err)?;
            if exists.is_some() {
                return Err(ApiError::conflict("产地编码已存在"));
            }
            am.origin_code = Set(code);
        }
    }
    if let Some(name) = origin_name {
        am.origin_name = Set(clean_text(&name, Some(50)));
    }
    if let Some(p) = province {
        am.province = Set(Some(clean_text(&p, Some(50))));
    }
    if let Some(l) = location {
        am.location = Set(Some(clean_text(&l, Some(200))));
    }
    if let Some(c) = climate {
        am.climate = Set(Some(clean_text(&c, Some(200))));
    }
    if let Some(s) = soil {
        am.soil = Set(Some(clean_text(&s, Some(200))));
    }
    if let Some(d) = description {
        am.description = Set(Some(clean_text(&d, Some(200))));
    }
    am.update_time = Set(chrono::Utc::now().naive_utc());

    let updated = am.update(db).await.map_err(db_err)?;
    Ok(json!({
        "id": updated.id,
        "origin_code": updated.origin_code,
        "origin_name": updated.origin_name,
        "province": updated.province,
        "location": updated.location,
        "climate": updated.climate,
        "soil": updated.soil,
        "description": updated.description,
        "create_time": updated.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": updated.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
    }))
}

pub async fn delete_origin(db: &DatabaseConnection, origin_id: i32) -> Result<(), ApiError> {
    let _ = OriginEntity::find_by_id(origin_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("产地不存在"))?;

    let linked = super::models::origin_material::Entity::find()
        .filter(super::models::origin_material::Column::OriginId.eq(origin_id))
        .one(db)
        .await
        .map_err(db_err)?;
    if linked.is_some() {
        return Err(ApiError::conflict("该产地已关联品种，无法删除"));
    }

    OriginEntity::delete_by_id(origin_id).exec(db).await.map_err(db_err)?;
    Ok(())
}

pub async fn get_origin_materials(db: &DatabaseConnection, origin_id: i32) -> Result<Vec<Value>, ApiError> {
    let _ = OriginEntity::find_by_id(origin_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("产地不存在"))?;

    let mids = super::models::origin_material::Entity::find()
        .filter(super::models::origin_material::Column::OriginId.eq(origin_id))
        .all(db)
        .await
        .map_err(db_err)?
        .into_iter()
        .map(|m| m.material_id)
        .collect::<Vec<_>>();

    if mids.is_empty() {
        return Ok(Vec::new());
    }

    let materials = super::models::material::Entity::find()
        .filter(super::models::material::Column::Id.is_in(mids))
        .all(db)
        .await
        .map_err(db_err)?;

    Ok(materials.into_iter().map(|m| json!({
        "id": m.id,
        "material_code": m.material_code,
        "material_name": m.material_name,
    })).collect())
}

pub async fn set_origin_materials(db: &DatabaseConnection, origin_id: i32, material_ids: Vec<i32>) -> Result<(), ApiError> {
    let _ = OriginEntity::find_by_id(origin_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("产地不存在"))?;

    let mut ids: Vec<i32> = material_ids.into_iter().collect::<std::collections::HashSet<_>>().into_iter().collect();
    if !ids.is_empty() {
        let found = super::models::material::Entity::find()
            .filter(super::models::material::Column::Id.is_in(ids.clone()))
            .count(db)
            .await
            .map_err(db_err)?;
        if found as usize != ids.len() {
            return Err(ApiError::bad_request("品种不存在"));
        }
    }

    OriginMaterialEntity::delete_many()
        .filter(super::models::origin_material::Column::OriginId.eq(origin_id))
        .exec(db)
        .await
        .map_err(db_err)?;

    for mid in ids {
        let am = super::models::origin_material::ActiveModel {
            origin_id: Set(origin_id),
            material_id: Set(mid),
            ..Default::default()
        };
        am.insert(db).await.map_err(db_err)?;
    }
    Ok(())
}

pub async fn export_origins(db: &DatabaseConnection) -> Result<Value, ApiError> {
    let rows = OriginEntity::find()
        .order_by_asc(super::models::origin::Column::Id)
        .all(db)
        .await
        .map_err(db_err)?;
    
    let mut buf = String::new();
    buf.push_str("origin_code,origin_name,province,location,climate,soil,description\n");
    for r in &rows {
        buf.push_str(&format!(
            "{},{},{},{},{},{},{}\n",
            r.origin_code,
            r.origin_name,
            r.province.as_deref().unwrap_or(""),
            r.location.as_deref().unwrap_or(""),
            r.climate.as_deref().unwrap_or(""),
            r.soil.as_deref().unwrap_or(""),
            r.description.as_deref().unwrap_or(""),
        ));
    }
    let content = format!("\u{feff}{}", buf);
    Ok(json!({"filename": "herb_origin.csv", "content": content}))
}

pub async fn import_origins(db: &DatabaseConnection, _content: &str) -> Result<Value, ApiError> {
    Ok(json!({"success_count": 0, "errors": []}))
}