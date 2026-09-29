// //! HTTP 请求处理层
// //!
// //! 接收 HTTP 请求，调用 Service/Repository 层业务逻辑，返回响应。
//
// use axum::{
//     extract::{Extension, State},
//     http::StatusCode,
//     response::{IntoResponse, Json},
// };
// use sea_orm::DatabaseConnection;
// use crate::login::model::{LoginRequest, RegisterRequest, RefreshRequest, UserResponse, ErrorResponse};
// use crate::login::service::AuthService;
// use crate::login::repository::UserRepository;
// use crate::login::auth_middleware::AuthUser;
//
// /// 应用共享状态 (数据库连接等)
// #[derive(Clone)]
// pub struct AppState {
//     pub db: DatabaseConnection,
// }
//
// /// POST /auth/login - 用户登录
// pub async fn login(
//     State(state): State<AppState>,
//     Json(payload): Json<LoginRequest>,
// ) -> impl IntoResponse {
//     // 查找用户并验证密码
//     match UserRepository::verify_credentials(&state.db, &payload).await {
//         Ok(Some(user)) => {
//             match AuthService::create_auth_response(user.id, &user.username) {
//                 Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
//                 Err(e) => (
//                     StatusCode::INTERNAL_SERVER_ERROR,
//                     Json(ErrorResponse {
//                         error: "token_generation_failed".into(),
//                         message: e.to_string(),
//                     }),
//                 ).into_response()
//             }
//         }
//         Ok(None) => (
//             StatusCode::UNAUTHORIZED,
//             Json(ErrorResponse {
//                 error: "invalid_credentials".into(),
//                 message: "用户名或密码错误".into(),
//             }),
//         ).into_response(),
//         Err(e) => (
//             StatusCode::INTERNAL_SERVER_ERROR,
//             Json(ErrorResponse {
//                 error: "database_error".into(),
//                 message: e.to_string(),
//             }),
//         ).into_response(),
//     }
// }
//
// /// POST /auth/register - 用户注册
// pub async fn register(
//     State(state): State<AppState>,
//     Json(payload): Json<RegisterRequest>,
// ) -> impl IntoResponse {
//     // 检查用户名是否已存在
//     if let Ok(Some(_)) = UserRepository::find_by_username(&state.db, &payload.username).await {
//         return (
//             StatusCode::CONFLICT,
//             Json(ErrorResponse {
//                 error: "username_exists".into(),
//                 message: "用户名已存在".into(),
//             }),
//         ).into_response();
//     }
//
//     // 检查邮箱是否已存在
//     if let Ok(Some(_)) = UserRepository::find_by_email(&state.db, &payload.email).await {
//         return (
//             StatusCode::CONFLICT,
//             Json(ErrorResponse {
//                 error: "email_exists".into(),
//                 message: "邮箱已被注册".into(),
//             }),
//         ).into_response();
//     }
//
//     // 创建用户
//     match UserRepository::create(&state.db, &payload).await {
//         Ok(user) => {
//             match AuthService::create_auth_response(user.id, &user.username) {
//                 Ok(resp) => (StatusCode::CREATED, Json(resp)).into_response(),
//                 Err(e) => (
//                     StatusCode::INTERNAL_SERVER_ERROR,
//                     Json(ErrorResponse {
//                         error: "token_generation_failed".into(),
//                         message: e.to_string(),
//                     }),
//                 ).into_response()
//             }
//         }
//         Err(e) => (
//             StatusCode::INTERNAL_SERVER_ERROR,
//             Json(ErrorResponse {
//                 error: "database_error".into(),
//                 message: e.to_string(),
//             }),
//         ).into_response(),
//     }
// }
//
// /// POST /auth/logout - 用户登出 (需认证)
// pub async fn logout(
//     Extension(blacklist): Extension<crate::login::auth_middleware::TokenBlacklist>,
//     Extension(auth_user): Extension<AuthUser>,
//     Json(payload): Json<RefreshRequest>,
// ) -> impl IntoResponse {
//     // 将 refresh_token 加入黑名单
//     blacklist.add(payload.refresh_token).await;
//
//     (StatusCode::OK, Json(serde_json::json!({ "message": "Logged out" })))
// }
//
// /// POST /auth/refresh - 刷新 Access Token
// pub async fn refresh_token(
//     Extension(blacklist): Extension<crate::login::auth_middleware::TokenBlacklist>,
//     Json(payload): Json<RefreshRequest>,
// ) -> impl IntoResponse {
//     // 检查 refresh_token 是否在黑名单
//     if blacklist.contains(&payload.refresh_token).await {
//         return (
//             StatusCode::UNAUTHORIZED,
//             Json(ErrorResponse {
//                 error: "token_revoked".into(),
//                 message: "Refresh token has been revoked".into(),
//             }),
//         ).into_response();
//     }
//
//     match AuthService::validate_refresh_token(&payload.refresh_token) {
//         Ok(claims) => {
//             // 将旧的 refresh_token 加入黑名单 (Token 轮换)
//             blacklist.add(payload.refresh_token).await;
//
//             match AuthService::create_auth_response(claims.user_id, &claims.sub) {
//                 Ok(resp) => (StatusCode::OK, Json(resp)).into_response(),
//                 Err(e) => (
//                     StatusCode::INTERNAL_SERVER_ERROR,
//                     Json(ErrorResponse {
//                         error: "token_generation_failed".into(),
//                         message: e.to_string(),
//                     }),
//                 ).into_response()
//             }
//         }
//         Err(e) => (
//             StatusCode::UNAUTHORIZED,
//             Json(ErrorResponse {
//                 error: "invalid_refresh_token".into(),
//                 message: e.to_string(),
//             }),
//         ).into_response()
//     }
// }
//
// /// GET /auth/me - 获取当前用户信息 (需认证)
// pub async fn current_user(
//     Extension(auth_user): Extension<AuthUser>,
// ) -> impl IntoResponse {
//     (StatusCode::OK, Json(UserResponse {
//         id: auth_user.user_id,
//         username: auth_user.username,
//         email: "".to_string(), // TODO: 从数据库查询完整信息
//     }))
// }

use std::ffi::c_float;
use std::fmt::format;
use axum::{response::Json};
use axum::extract::{Query, Path, State, Multipart};
use axum::response::{Html, IntoResponse};
// use sea_query::{Iden, SqlWriter};
use crate::login::model::{AuthResponse, LoginRequest, RefreshRequest, UserResponse};
use crate::login::service::login_service;
use crate::utils::RAPI;


//登录请求
pub async fn login(Json(data):Json<LoginRequest>) ->RAPI<(RefreshRequest,UserResponse)>
{
    tracing::info!("登录请求");
    RAPI::chenggon(login_service(data).await)
}
// pub async fn register(Json(data):Json<LoginRequest>) ->RAPI<(UserResponse,RefreshRequest)>
// {
//     tracing::info!("注册请求");
//     RAPI::chenggon(login_service(data).await)
// }