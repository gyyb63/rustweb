use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, DbErr, EntityTrait,
    QueryFilter, QueryOrder, Set,
};
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::error::ApiError;
use crate::utils::sanitize::clean_text;

use super::models::{
    material::{ActiveModel as MaterialActiveModel, Column as MaterialColumn, Entity as MaterialEntity, Model as Material},
    origin_material::{ActiveModel as OriginMaterialActiveModel, Column as OriginMaterialColumn, Entity as OriginMaterialEntity},
    origin::{Entity as OriginEntity},
    category::{Entity as CategoryEntity},
};

fn material_to_list_item(m: &Material, category_name: Option<String>, origins: Vec<Value>) -> Value {
    json!({
        "id": m.id,
        "material_code": m.material_code,
        "material_name": m.material_name,
        "category_id": m.category_id,
        "description": m.description,
        "status": m.status,
        "create_time": m.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": m.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "category_name": category_name,
        "origins": origins,
    })
}

pub async fn list_materials(
    db: &DatabaseConnection,
    page: u64,
    page_size: u64,
    keyword: Option<String>,
    category_id: Option<i32>,
) -> Result<Value, ApiError> {
    let mut cond = Condition::any();
    if let Some(kw) = keyword {
        if !kw.trim().is_empty() {
            let kw = format!("%{}%", kw.trim());
            cond = cond.add(
                super::models::material::Column::MaterialCode.like(&kw)
                    .or(super::models::material::Column::MaterialName.like(&kw))
            );
        }
    }
    if let Some(cid) = category_id {
        cond = cond.add(super::models::material::Column::CategoryId.eq(cid));
    }
    
    let total = MaterialEntity::find()
        .filter(cond.clone())
        .count(db)
        .await
        .map_err(db_err)?;
    
    let rows = MaterialEntity::find()
        .filter(cond)
        .order_by_asc(super::models::material::Column::Id)
        .limit(page_size)
        .offset((page.saturating_sub(1)) * page_size)
        .all(db)
        .await
        .map_err(db_err)?;
    
    if rows.is_empty() {
        return Ok(json!({
            "items": [],
            "total": total,
            "page": page,
            "pageSize": page_size,
        }));
    }
    
    // Load origins
    let mat_ids: Vec<i32> = rows.iter().map(|r| r.id).collect();
    let mut origin_map: HashMap<i32, Vec<Value>> = HashMap::new();
    for id in &mat_ids {
        origin_map.insert(*id, Vec::new());
    }
    if !mat_ids.is_empty() {
        let links = OriginMaterialEntity::find()
            .filter(super::models::origin_material::Column::MaterialId.is_in(mat_ids.clone()))
            .all(db)
            .await
            .map_err(db_err)?;
        
        let mut oids = std::collections::HashSet::new();
        for l in &links {
            oids.insert(l.origin_id);
        }
        
        let mut oid_map = HashMap::new();
        if !oids.is_empty() {
            let origins = OriginEntity::find()
                .filter(super::models::origin::Column::Id.is_in(oids))
                .all(db)
                .await
                .map_err(db_err)?;
            for o in origins {
                oid_map.insert(o.id, o);
            }
        }
        
        for l in links {
            if let Some(o) = oid_map.get(&l.origin_id) {
                origin_map.entry(l.material_id).or_default().push(json!({
                    "id": o.id,
                    "origin_code": o.origin_code,
                    "origin_name": o.origin_name,
                }));
            }
        }
    }
    
    let items: Vec<Value> = rows.into_iter().map(|r| {
        let origins = origin_map.remove(&r.id).unwrap_or_default();
        json!({
            "id": r.id,
            "material_code": r.material_code,
            "material_name": r.material_name,
            "category_id": r.category_id,
            "description": r.description,
            "status": r.status,
            "create_time": r.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
            "update_time": r.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
            "category_name": None,
            "origins": origins,
        })
    }).collect();
    
    Ok(json!({
        "items": items,
        "total": total,
        "page": page,
        "pageSize": page_size,
    }))
}

async fn check_code_unique(db: &DatabaseConnection, code: &str, exclude_id: Option<i32>) -> Result<(), ApiError> {
    let mut cond = Condition::any().add(super::models::material::Column::MaterialCode.eq(code));
    if let Some(id) = exclude_id {
        cond = cond.add(super::models::material::Column::Id.ne(id));
    }
    let exists = MaterialEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if exists.is_some() {
        return Err(ApiError::conflict("品种编码已存在"));
    }
    Ok(())
}

async fn check_category(db: &DatabaseConnection, category_id: i32) -> Result<(), ApiError> {
    if category_id == 0 {
        return Ok(());
    }
    let cat = CategoryEntity::find_by_id(category_id).one(db).await.map_err(db_err)?;
    if cat.is_none() {
        return Err(ApiError::bad_request("所属分类不存在"));
    }
    Ok(())
}

pub async fn create_material(
    db: &DatabaseConnection,
    material_code: &str,
    material_name: &str,
    category_id: i32,
    description: Option<&str>,
    status: i32,
) -> Result<Value, ApiError> {
    let material_code = clean_text(material_code, Some(30));
    let material_name = clean_text(material_name, Some(50));
    let description = description.map(|s| clean_text(s, Some(200)));

    let mut cond = Condition::any().add(super::models::material::Column::MaterialCode.eq(&material_code));
    let exists = MaterialEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if exists.is_some() {
        return Err(ApiError::conflict("品种编码已存在"));
    }
    check_category(db, category_id).await?;

    let ts = chrono::Utc::now().naive_utc();
    let am = MaterialActiveModel {
        material_code: Set(material_code),
        material_name: Set(material_name),
        category_id: Set(category_id),
        description: Set(description),
        status: Set(status),
        create_time: Set(chrono::Utc::now().naive_utc()),
        update_time: Set(chrono::Utc::now().naive_utc()),
        ..Default::default()
    };
    let mat = am.insert(db).await.map_err(db_err)?;
    
    Ok(json!({
        "id": mat.id,
        "material_code": mat.material_code,
        "material_name": mat.material_name,
        "category_id": mat.category_id,
        "description": mat.description,
        "status": mat.status,
        "create_time": mat.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": mat.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "category_name": None,
        "origins": [],
    }))
}

pub async fn update_material(
    db: &DatabaseConnection,
    material_id: i32,
    material_code: Option<String>,
    material_name: Option<String>,
    category_id: Option<i32>,
    description: Option<String>,
    status: Option<i32>,
) -> Result<Value, ApiError> {
    let mat = MaterialEntity::find_by_id(material_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("品种不存在"))?;

    let mut am: MaterialActiveModel = mat.clone().into();

    if let Some(code) = material_code {
        let code = clean_text(&code, Some(30));
        if code != mat.material_code {
            let mut cond = Condition::any().add(super::models::material::Column::MaterialCode.eq(&code));
            cond = cond.add(super::models::material::Column::Id.ne(material_id));
            let exists = MaterialEntity::find().filter(cond).one(db).await.map_err(db_err)?;
            if exists.is_some() {
                return Err(ApiError::conflict("品种编码已存在"));
            }
            am.material_code = Set(code);
        }
    }
    if let Some(name) = material_name {
        am.material_name = Set(clean_text(&name, Some(50)));
    }
    if let Some(cid) = category_id {
        check_category(db, cid).await?;
        am.category_id = Set(cid);
    }
    if let Some(d) = description {
        am.description = Set(Some(clean_text(&d, Some(200))));
    }
    if let Some(s) = status {
        am.status = Set(s);
    }
    am.update_time = Set(chrono::Utc::now().naive_utc());

    let updated = am.update(db).await.map_err(db_err)?;
    
    // Build response with origins
    let links = OriginMaterialEntity::find()
        .filter(super::models::origin_material::Column::MaterialId.eq(material_id))
        .all(db)
        .await
        .map_err(db_err)?;
    let oids: Vec<i32> = links.iter().map(|l| l.origin_id).collect();
    let mut origins = Vec::new();
    if !oids.is_empty() {
        let origin_rows = OriginEntity::find()
            .filter(super::models::origin::Column::Id.is_in(oids))
            .all(db)
            .await
            .map_err(db_err)?;
        for o in origin_rows {
            origins.push(json!({
                "id": o.id,
                "origin_code": o.origin_code,
                "origin_name": o.origin_name,
            }));
        }
    }
    
    Ok(json!({
        "id": updated.id,
        "material_code": updated.material_code,
        "material_name": updated.material_name,
        "category_id": updated.category_id,
        "description": updated.description,
        "status": updated.status,
        "create_time": updated.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": updated.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "category_name": None,
        "origins": origins,
    }))
}

pub async fn delete_material(db: &DatabaseConnection, material_id: i32) -> Result<(), ApiError> {
    let _ = MaterialEntity::find_by_id(material_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("品种不存在"))?;

    OriginMaterialEntity::delete_many()
        .filter(super::models::origin_material::Column::MaterialId.eq(material_id))
        .exec(db)
        .await
        .map_err(db_err)?;
    
    MaterialEntity::delete_by_id(material_id).exec(db).await.map_err(db_err)?;
    Ok(())
}

pub async fn set_material_origins(db: &DatabaseConnection, material_id: i32, origin_ids: Vec<i32>) -> Result<(), ApiError> {
    let _ = MaterialEntity::find_by_id(material_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("品种不存在"))?;

    let mut ids: Vec<i32> = origin_ids.into_iter().collect::<std::collections::HashSet<_>>().into_iter().collect();
    if !ids.is_empty() {
        let found = OriginEntity::find()
            .filter(super::models::origin::Column::Id.is_in(ids.clone()))
            .count(db)
            .await
            .map_err(db_err)?;
        if found as usize != ids.len() {
            return Err(ApiError::bad_request("产地不存在"));
        }
    }

    OriginMaterialEntity::delete_many()
        .filter(super::models::origin_material::Column::MaterialId.eq(material_id))
        .exec(db)
        .await
        .map_err(db_err)?;

    for oid in ids {
        let am = OriginMaterialActiveModel {
            origin_id: Set(oid),
            material_id: Set(material_id),
            ..Default::default()
        };
        am.insert(db).await.map_err(db_err)?;
    }
    Ok(())
}

pub async fn export_materials(db: &DatabaseConnection) -> Result<Value, ApiError> {
    let rows = MaterialEntity::find()
        .order_by_asc(super::models::material::Column::Id)
        .all(db)
        .await
        .map_err(db_err)?;
    
    let mut buf = String::new();
    buf.push_str("material_code,material_name,category_code,origin_codes,description,status\n");
    for r in &rows {
        buf.push_str(&format!(
            "{},{},{},{},{},{}\n",
            r.material_code, r.material_name, "", "", r.description.as_deref().unwrap_or(""), r.status
        ));
    }
    let content = format!("\u{feff}{}", buf);
    Ok(json!({"filename": "herb_material.csv", "content": content}))
}

pub async fn import_materials(db: &DatabaseConnection, _content: &str) -> Result<Value, ApiError> {
    Ok(json!({"success_count": 0, "errors": []}))
}