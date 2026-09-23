use actix_web::{web, HttpRequest, HttpResponse};
use serde::Deserialize;

use crate::error::ApiError;
use crate::response;
use crate::state::AppState;

use super::deps::{bearer_token, current_user_id, require_any};
use super::permissions::permission_catalog_json;
use super::service;

#[derive(Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterReq {
    pub username: String,
    pub password: String,
    pub name: String,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
}

#[derive(Deserialize)]
pub struct RoleReq {
    #[serde(rename = "roleCode")]
    pub role_code: String,
    #[serde(rename = "roleName")]
    pub role_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub permissions: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoleUpdateReq {
    #[serde(default)]
    pub role_name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub permissions: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssignRolesReq {
    pub role_id: Vec<i32>,
}

fn client_ip(req: &HttpRequest) -> String {
    req.connection_info()
        .realip_remote_addr()
        .unwrap_or("")
        .to_string()
}

// ---------------- 认证 ----------------

async fn login(data: web::Data<AppState>, req: HttpRequest, body: web::Json<LoginReq>) -> Result<HttpResponse, ApiError> {
    let ip = client_ip(&req);
    let data = service::login(&data.db, &body.username, &body.password, &ip).await?;
    Ok(HttpResponse::Ok().json(response::ok("登录成功", data)))
}

async fn register(data: web::Data<AppState>, req: HttpRequest, body: web::Json<RegisterReq>) -> Result<HttpResponse, ApiError> {
    let ip = client_ip(&req);
    let data = service::register(
        &data.db,
        &body.username,
        &body.password,
        &body.name,
        body.email.as_deref(),
        body.phone.as_deref(),
        &ip,
    )
    .await?;
    Ok(HttpResponse::Ok().json(response::ok("注册成功", data)))
}

async fn logout(req: HttpRequest) -> Result<HttpResponse, ApiError> {
    let token = bearer_token(&req)?;
    crate::utils::auth::blacklist_token(&token);
    crate::utils::auth::clear_blacklist();
    Ok(HttpResponse::Ok().json(response::ok_empty("退出成功")))
}

async fn me(data: web::Data<AppState>, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    let user_id = current_user_id(&req)?;
    let data = service::user_me(&data.db, user_id).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn permissions(data: web::Data<AppState>, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    let operator = current_user_id(&req)?;
    require_any(&data.db, operator, &["role:manage"]).await?;
    let user_id = current_user_id(&req)?;
    let data = service::user_permissions(&data.db, user_id).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn assign_roles(
    data: web::Data<AppState>,
    req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<AssignRolesReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&req)?;
    require_any(&data.db, operator_id, &["role:manage"]).await?;
    let user_id = path.into_inner();
    let data = service::assign_user_roles(&data.db, user_id, body.role_id.clone(), operator_id).await?;
    Ok(HttpResponse::Ok().json(response::ok("分配成功", data)))
}

// ---------------- 角色 ----------------

async fn list_roles(data: web::Data<AppState>, req: HttpRequest) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&req)?;
    require_any(&data.db, operator_id, &["role:manage"]).await?;
    let data = service::list_roles(&data.db).await?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", data)))
}

async fn create_role(data: web::Data<AppState>, req: HttpRequest, body: web::Json<RoleReq>) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&req)?;
    require_any(&data.db, operator_id, &["role:manage"]).await?;
    let data = service::create_role(
        &data.db,
        &body.role_code,
        &body.role_name,
        body.description.as_deref(),
        body.permissions.clone(),
        operator_id,
    )
    .await?;
    Ok(HttpResponse::Ok().json(response::ok("创建成功", data)))
}

async fn update_role(
    data: web::Data<AppState>,
    req: HttpRequest,
    path: web::Path<i32>,
    body: web::Json<RoleUpdateReq>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&req)?;
    require_any(&data.db, operator_id, &["role:manage"]).await?;
    let role_id = path.into_inner();
    let data = service::update_role(
        &data.db,
        role_id,
        body.role_name.clone(),
        body.description.clone(),
        body.permissions.clone(),
        operator_id,
    )
    .await?;
    Ok(HttpResponse::Ok().json(response::ok("更新成功", data)))
}

async fn delete_role(
    data: web::Data<AppState>,
    req: HttpRequest,
    path: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let operator_id = current_user_id(&req)?;
    require_any(&data.db, operator_id, &["role:manage"]).await?;
    let role_id = path.into_inner();
    service::delete_role(&data.db, role_id, operator_id).await?;
    Ok(HttpResponse::Ok().json(response::ok_empty("删除成功")))
}

async fn permissions_catalog(req: HttpRequest) -> Result<HttpResponse, ApiError> {
    current_user_id(&req)?;
    Ok(HttpResponse::Ok().json(response::ok("查询成功", permission_catalog_json())))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    let user_scope = web::scope("/api/v1/user")
        .service(web::resource("").route(web::post().to(login)))
        .route("/register", web::post().to(register))
        .route("/logout", web::get().to(logout))
        .route("/me", web::get().to(me))
        .route("/permissions", web::get().to(permissions))
        .route("/{user_id}/roles", web::patch().to(assign_roles));

    let role_scope = web::scope("/api/v1/role")
        .route("/permissions-catalog", web::get().to(permissions_catalog))
        .route("", web::get().to(list_roles))
        .route("", web::post().to(create_role))
        .route("/{role_id}", web::patch().to(update_role))
        .route("/{role_id}", web::delete().to(delete_role));

    cfg.service(user_scope).service(role_scope);
}