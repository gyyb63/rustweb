use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, DbErr, EntityTrait,
    QueryFilter, QueryOrder, Set,
};
use serde_json::{json, Value};
use std::collections::HashMap;

use crate::error::ApiError;
use crate::utils::sanitize::clean_text;

use super::models::{
    category::{ActiveModel as CategoryActiveModel, Column as CategoryColumn, Entity as CategoryEntity, Model as Category},
    material::{Entity as MaterialEntity},
};

fn db_err(e: DbErr) -> ApiError {
    ApiError::internal(format!("数据库错误: {e}"))
}

fn now() -> sea_orm::prelude::DateTime {
    chrono::Utc::now().naive_utc()
}

fn category_to_json(c: &Category) -> Value {
    json!({
        "id": c.id,
        "category_code": c.category_code,
        "category_name": c.category_name,
        "parent_id": c.parent_id,
        "sort": c.sort,
        "status": c.status,
        "description": c.description,
        "create_time": c.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": c.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
    })
}

fn build_tree(rows: Vec<Category>) -> Vec<Value> {
    let mut nodes: HashMap<i32, Value> = HashMap::new();
    for r in &rows {
        nodes.insert(r.id, category_to_json(r));
    }
    let mut roots = Vec::new();
    for r in rows {
        let node = nodes.remove(&r.id).unwrap();
        if r.parent_id != 0 && nodes.contains_key(&r.parent_id) {
            if let Some(parent) = nodes.get_mut(&r.parent_id) {
                if let Some(children) = parent.get_mut("children") {
                    if let Some(arr) = children.as_array_mut() {
                        arr.push(node.clone());
                    }
                }
            }
        } else {
            roots.push(node);
        }
    }
    for (_, node) in nodes {
        roots.push(node);
    }
    roots
}

async fn check_code_unique(db: &DatabaseConnection, code: &str, exclude_id: Option<i32>) -> Result<(), ApiError> {
    let mut cond = Condition::any().add(super::models::category::Column::CategoryCode.eq(code));
    if let Some(id) = exclude_id {
        cond = cond.add(super::models::category::Column::Id.ne(id));
    }
    let exists = CategoryEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if exists.is_some() {
        return Err(ApiError::conflict("分类编码已存在"));
    }
    Ok(())
}

pub async fn list_categories(db: &DatabaseConnection) -> Result<Vec<Value>, ApiError> {
    let rows = CategoryEntity::find()
        .order_by_asc(super::models::category::Column::ParentId)
        .order_by_asc(super::models::category::Column::Sort)
        .all(db)
        .await
        .map_err(db_err)?;
    Ok(build_tree(rows))
}

pub async fn create_category(
    db: &DatabaseConnection,
    category_code: &str,
    category_name: &str,
    parent_id: i32,
    sort: i32,
    status: i32,
    description: Option<&str>,
) -> Result<Value, ApiError> {
    let category_code = clean_text(category_code, Some(30));
    let category_name = clean_text(category_name, Some(50));
    let description = description.map(|s| clean_text(s, Some(200)));

    let mut cond = Condition::any().add(super::models::category::Column::CategoryCode.eq(&category_code));
    let exists = CategoryEntity::find().filter(cond).one(db).await.map_err(db_err)?;
    if exists.is_some() {
        return Err(ApiError::conflict("分类编码已存在"));
    }

    if parent_id != 0 {
        let parent = CategoryEntity::find_by_id(parent_id).one(db).await.map_err(db_err)?;
        if parent.is_none() {
            return Err(ApiError::bad_request("父分类不存在"));
        }
    }

    let ts = chrono::Utc::now().naive_utc();
    let am = CategoryActiveModel {
        category_code: Set(category_code),
        category_name: Set(category_name),
        parent_id: Set(parent_id),
        sort: Set(sort),
        status: Set(status),
        description: Set(description),
        create_time: Set(chrono::Utc::now().naive_utc()),
        update_time: Set(chrono::Utc::now().naive_utc()),
        ..Default::default()
    };
    let cat = am.insert(db).await.map_err(db_err)?;
    Ok(json!({
        "id": cat.id,
        "category_code": cat.category_code,
        "category_name": cat.category_name,
        "parent_id": cat.parent_id,
        "sort": cat.sort,
        "status": cat.status,
        "description": cat.description,
        "create_time": cat.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": cat.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "children": [],
    }))
}

pub async fn update_category(
    db: &DatabaseConnection,
    category_id: i32,
    category_code: Option<String>,
    category_name: Option<String>,
    parent_id: Option<i32>,
    sort: Option<i32>,
    status: Option<i32>,
    description: Option<String>,
) -> Result<Value, ApiError> {
    let cat = CategoryEntity::find_by_id(category_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("分类不存在"))?;

    let mut am: CategoryActiveModel = cat.clone().into();

    if let Some(code) = category_code {
        let code = clean_text(&code, Some(30));
        if code != cat.category_code {
            let mut cond = Condition::any().add(super::models::category::Column::CategoryCode.eq(&code));
            cond = cond.add(super::models::category::Column::Id.ne(category_id));
            let exists = CategoryEntity::find().filter(cond).one(db).await.map_err(db_err)?;
            if exists.is_some() {
                return Err(ApiError::conflict("分类编码已存在"));
            }
            am.category_code = Set(code);
        }
    }
    if let Some(name) = category_name {
        am.category_name = Set(clean_text(&name, Some(50)));
    }
    if let Some(pid) = parent_id {
        if pid != cat.parent_id {
            if pid != 0 {
                let parent = CategoryEntity::find_by_id(pid).one(db).await.map_err(db_err)?;
                if parent.is_none() {
                    return Err(ApiError::bad_request("父分类不存在"));
                }
                if pid == category_id {
                    return Err(ApiError::bad_request("父分类不能是自身"));
                }
            }
            am.parent_id = Set(pid);
        }
    }
    if let Some(s) = sort {
        am.sort = Set(s);
    }
    if let Some(s) = status {
        am.status = Set(s);
    }
    if let Some(d) = description {
        am.description = Set(Some(clean_text(&d, Some(200))));
    }
    am.update_time = Set(chrono::Utc::now().naive_utc());

    let updated = am.update(db).await.map_err(db_err)?;
    Ok(json!({
        "id": updated.id,
        "category_code": updated.category_code,
        "category_name": updated.category_name,
        "parent_id": updated.parent_id,
        "sort": updated.sort,
        "status": updated.status,
        "description": updated.description,
        "create_time": updated.create_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "update_time": updated.update_time.format("%Y-%m-%dT%H:%M:%S").to_string(),
        "children": [],
    }))
}

pub async fn delete_category(db: &DatabaseConnection, category_id: i32) -> Result<(), ApiError> {
    let _ = CategoryEntity::find_by_id(category_id)
        .one(db)
        .await
        .map_err(db_err)?
        .ok_or_else(|| ApiError::not_found("分类不存在"))?;

    let child = CategoryEntity::find()
        .filter(super::models::category::Column::ParentId.eq(category_id))
        .one(db)
        .await
        .map_err(db_err)?;
    if child.is_some() {
        return Err(ApiError::conflict("该分类下存在子分类，无法删除"));
    }

    let linked = super::models::material::Entity::find()
        .filter(super::models::material::Column::CategoryId.eq(category_id))
        .one(db)
        .await
        .map_err(db_err)?;
    if linked.is_some() {
        return Err(ApiError::conflict("该分类已被品种引用，无法删除"));
    }

    CategoryEntity::delete_by_id(category_id).exec(db).await.map_err(db_err)?;
    Ok(())
}

pub async fn export_categories(db: &DatabaseConnection) -> Result<Value, ApiError> {
    let rows = CategoryEntity::find()
        .order_by_asc(super::models::category::Column::Id)
        .all(db)
        .await
        .map_err(db_err)?;
    
    let mut buf = String::new();
    buf.push_str("category_code,category_name,parent_code,description,sort,status\n");
    for r in &rows {
        let parent_code = if r.parent_id == 0 {
            String::new()
        } else {
            "".to_string()
        };
        let desc = r.description.as_deref().unwrap_or("");
        buf.push_str(&format!(
            "{},{},{},{},{},{}\n",
            r.category_code, r.category_name, "", desc, r.sort, r.status
        ));
    }
    let content = format!("\u{feff}{}", buf);
    Ok(json!({"filename": "herb_category.csv", "content": content}))
}

pub async fn import_categories(db: &DatabaseConnection, _content: &str) -> Result<Value, ApiError> {
    Ok(json!({"success_count": 0, "errors": []}))
}