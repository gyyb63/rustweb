use actix_web::{web, HttpRequest, HttpResponse};
use serde::{Deserialize, Deserializer};

use crate::error::ApiError;
use crate::response;
use crate::state::AppState;

use super::deps::{current_user_id, require_any};
use crate::herb::category::{list_categories as svc_list_categories, create_category as svc_create_category, update_category as svc_update_category, delete_category as svc_delete_category, export_categories as svc_export_categories, import_categories as svc_import_categories};
use crate::herb::origin::{list_origins as svc_list_origins, create_origin as svc_create_origin, update_origin as svc_update_origin, delete_origin as svc_delete_origin, get_origin_materials as svc_get_origin_materials, set_origin_materials as svc_set_origin_materials, export_origins as svc_export_origins, import_origins as svc_import_origins};
use crate::herb::material::{list_materials as svc_list_materials, create_material as svc_create_material, update_material as svc_update_material, delete_material as svc_delete_material, set_material_origins as svc_set_material_origins, export_materials as svc_export_materials, import_materials as svc_import_materials};

fn deserialize_empty_string_as_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if s.is_empty() { Ok(None) } else { Ok(Some(s)) }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryCreateReq {
    pub category_code: String,
    pub category_name: String,
    #[serde(default)]
    pub parent_id: i32,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub status: i32,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryUpdateReq {
    #[serde(default)]
    pub category_code: Option<String>,
    #[serde(default)]
    pub category_name: Option<String>,
    #[serde(default)]
    pub parent_id: Option<i32>,
    #[serde(default)]
    pub sort: Option<i32>,
    #[serde(default)]
    pub status: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginCreateReq {
    pub origin_code: String,
    pub origin_name: String,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub province: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub location: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub climate: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub soil: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginUpdateReq {
    #[serde(default)]
    pub origin_code: Option<String>,
    #[serde(default)]
    pub origin_name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub province: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub location: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub climate: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub soil: Option<String>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub description: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialCreateReq {
    pub material_code: String,
    pub material_name: String,
    #[serde(default)]
    pub category_id: i32,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub status: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialUpdateReq {
    #[serde(default)]
    pub material_code: Option<String>,
    #[serde(default)]
    pub material_name: Option<String>,
    #[serde(default)]
    pub category_id: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_empty_string_as_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub status: Option<i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdsReq {
    #[serde(default)]
    pub ids: Vec<i32>,
}

#[derive(Deserialize)]
pub struct ImportReq {
    pub content: String,
}

#[derive(Deserialize)]
pub struct OriginListQuery {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    pub keyword: Option<String>,
}

fn default_page() -> u64 { 1 }
fn default_page_size() -> u64 { 20 }

#[derive(Deserialize)]
pub struct MaterialListQuery {
    #[serde(default = "default_page")]
    pub page: u64,
    #[serde(default = "default_page_size")]
    pub page_size: u64,
    pub keyword: Option<String>,
    pub category_id: Option<i32>,
}

// ---------------- Category ----------------

async fn handle_list_categories(data: web::Data<AppState>, _req: HttpRequest) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["category:manage"]).await?;
    let data = list_categories(&data.db).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn handle_create_category(data: web::Data<AppState>, _req: HttpRequest, body: web::Json<CategoryCreateReq>) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["category:manage"]).await?;
    let data = create_category(
        &data.db,
        &body.category_code,
        &body.category_name,
        body.parent_id,
        body.sort,
        body.status,
        body.description.as_deref(),
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("创建成功", data)))
}

async fn handle_update_category(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<CategoryUpdateReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["category:manage"]).await?;
    let category_id = path.into_inner();
    let data = update_category(
        &data.db,
        category_id,
        body.category_code.clone(),
        body.category_name.clone(),
        body.parent_id,
        body.sort,
        body.status,
        body.description.clone(),
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("更新成功", data)))
}

async fn handle_delete_category(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["category:manage"]).await?;
    let category_id = path.into_inner();
    delete_category(&data.db, category_id).await?;
    Ok(HttpResponse::Ok().json(response::ok_empty("删除成功")))
}

async fn handle_export_category(
    data: web::Data<AppState>,
    _req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["category:manage"]).await?;
    let data = export_categories(&data.db).await?;
    Ok(HttpResponse::Ok().json(response::ok("导出成功", data)))
}

async fn handle_import_category(
    data: web::Data<AppState>,
    _req: HttpRequest,
    body: web::Json<ImportReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["category:manage"]).await?;
    let result = import_categories(&data.db, &body.content).await?;
    if let Some(errors) = result.get("errors").and_then(|e| e.as_array()) {
        if !errors.is_empty() {
            return Ok(HttpResponse::BadRequest().json(response::err(400, &format!("存在 {} 行校验错�?, errors.len()))));
        }
    }
    Ok(HttpResponse::Ok().json(response::ok("导入成功", result)))
}

// ---------------- Origin ----------------

async fn handle_list_origins(data: web::Data<AppState>, _req: HttpRequest, query: web::Query<OriginListQuery>) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let data = list_origins(
        &data.db,
        query.page,
        query.page_size,
        query.keyword.clone(),
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn handle_create_origin(data: web::Data<AppState>, _req: HttpRequest, body: web::Json<OriginCreateReq>) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let data = create_origin(
        &data.db,
        &body.origin_code,
        &body.origin_name,
        body.province.as_deref(),
        body.location.as_deref(),
        body.climate.as_deref(),
        body.soil.as_deref(),
        body.description.as_deref(),
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("创建成功", data)))
}

async fn handle_update_origin(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<OriginUpdateReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let origin_id = path.into_inner();
    let data = update_origin(
        &data.db,
        origin_id,
        body.origin_code.clone(),
        body.origin_name.clone(),
        body.province.clone(),
        body.location.clone(),
        body.climate.clone(),
        body.soil.clone(),
        body.description.clone(),
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("更新成功", data)))
}

async fn handle_delete_origin(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let origin_id = path.into_inner();
    delete_origin(&data.db, origin_id).await?;
    Ok(HttpResponse::Ok().json(response::ok_empty("删除成功")))
}

async fn handle_origin_materials(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let origin_id = path.into_inner();
    let data = get_origin_materials(&data.db, origin_id).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn handle_set_origin_materials(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<IdsReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let origin_id = path.into_inner();
    set_origin_materials(&data.db, origin_id, body.ids.clone()).await?;
    Ok(HttpResponse::Ok().json(response::ok_empty("更新成功")))
}

async fn handle_export_origin(
    data: web::Data<AppState>,
    _req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let data = export_origins(&data.db).await?;
    Ok(HttpResponse::Ok().json(response::ok("导出成功", data)))
}

async fn handle_import_origin(
    data: web::Data<AppState>,
    _req: HttpRequest,
    body: web::Json<ImportReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["origin:manage"]).await?;
    let result = import_origins(&data.db, &body.content).await?;
    if let Some(errors) = result.get("errors").and_then(|e| e.as_array()) {
        if !errors.is_empty() {
            return Ok(HttpResponse::BadRequest().json(response::err(400, &format!("存在 {} 行校验错�?, errors.len()))));
        }
    }
    Ok(HttpResponse::Ok().json(response::ok("导入成功", result)))
}

// ---------------- Material ----------------

async fn handle_list_materials(data: web::Data<AppState>, _req: HttpRequest, query: web::Query<MaterialListQuery>) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let data = list_materials(
        &data.db,
        query.page,
        query.page_size,
        query.keyword.clone(),
        query.category_id,
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn handle_create_material(data: web::Data<AppState>, _req: HttpRequest, body: web::Json<MaterialCreateReq>) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let data = create_material(
        &data.db,
        &body.material_code,
        &body.material_name,
        body.category_id,
        body.description.as_deref(),
        body.status,
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("创建成功", data)))
}

async fn handle_update_material(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<MaterialUpdateReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let material_id = path.into_inner();
    let data = update_material(
        &data.db,
        material_id,
        body.material_code.clone(),
        body.material_name.clone(),
        body.category_id,
        body.description.clone(),
        body.status,
    ).await?;
    Ok(HttpResponse::Ok().json(response::ok("更新成功", data)))
}

async fn handle_delete_material(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let material_id = path.into_inner();
    delete_material(&data.db, material_id).await?;
    Ok(HttpResponse::Ok().json(response::ok_empty("删除成功")))
}

async fn handle_set_material_origins(
    data: web::Data<AppState>,
    _req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<IdsReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let material_id = path.into_inner();
    set_material_origins(&data.db, material_id, body.ids.clone()).await?;
    Ok(HttpResponse::Ok().json(response::ok_empty("更新成功")))
}

async fn handle_export_material(
    data: web::Data<AppState>,
    _req: HttpRequest,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let data = export_materials(&data.db).await?;
    Ok(HttpResponse::Ok().json(response::ok("导出成功", data)))
}

async fn handle_import_material(
    data: web::Data<AppState>,
    _req: HttpRequest,
    body: web::Json<ImportReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&_req)?;
    require_any(&data.db, operator_id, &["herb:manage"]).await?;
    let result = import_materials(&data.db, &body.content).await?;
    if let Some(errors) = result.get("errors").and_then(|e| e.as_array()) {
        if !errors.is_empty() {
            return Ok(HttpResponse::BadRequest().json(response::err(400, &format!("存在 {} 行校验错�?, errors.len()))));
        }
    }
    Ok(HttpResponse::Ok().json(response::ok("导入成功", result)))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    let category_scope = web::scope("/api/v1/herb-category")
        .route("/list", web::get().to(list_categories))
        .route("", web::post().to(create_category))
        .route("/{category_id}", web::put().to(update_category))
        .route("/{category_id}", web::delete().to(delete_category))
        .route("/export", web::get().to(export_category))
        .route("/import", web::post().to(import_category));

    let origin_scope = web::scope("/api/v1/herb-origin")
        .route("/list", web::get().to(list_origins))
        .route("", web::post().to(create_origin))
        .route("/{origin_id}", web::put().to(update_origin))
        .route("/{origin_id}", web::delete().to(delete_origin))
        .route("/{origin_id}/materials", web::get().to(origin_materials))
        .route("/{origin_id}/materials", web::put().to(set_origin_materials))
        .route("/export", web::get().to(export_origin))
        .route("/import", web::post().to(import_origin));

    let material_scope = web::scope("/api/v1/herb-material")
        .route("/list", web::get().to(list_materials))
        .route("", web::post().to(create_material))
        .route("/{material_id}", web::put().to(update_material))
        .route("/{material_id}", web::delete().to(delete_material))
        .route("/{material_id}/origins", web::put().to(set_material_origins))
        .route("/export", web::get().to(export_material))
        .route("/import", web::post().to(import_material));

    cfg.service(category_scope)
        .service(origin_scope)
        .service(material_scope);
}
