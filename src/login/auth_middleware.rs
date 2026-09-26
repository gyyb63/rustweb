// //! 认证中间件
//
// use axum::{
//     extract::{Extension, Request},
//     http::{HeaderMap, StatusCode},
//     middleware::Next,
//     response::{IntoResponse, Json},
// };
// use crate::login::model::ErrorResponse;
// // use crate::login::service::AuthService;
//
// #[derive(Clone, Debug)]
// pub struct AuthUser {
//     pub user_id: i64,
//     pub username: String,
// }
//
// /// 刷新 Token 黑名单 (内存存储，生产环境应用 Redis)
// use std::sync::Arc;
// use tokio::sync::RwLock;
//
// #[derive(Clone, Default)]
// pub struct TokenBlacklist {
//     inner: Arc<RwLock<std::collections::HashSet<String>>>,
// }
//
// impl TokenBlacklist {
//     pub fn new() -> Self {
//         Self::default()
//     }
//
//     pub async fn add(&self, token: String) {
//         self.inner.write().await.insert(token);
//     }
//
//     pub async fn contains(&self, token: &str) -> bool {
//         self.inner.read().await.contains(token)
//     }
// }
//
// /// 认证中间件 - 验证 Access Token 并注入 AuthUser
// pub async fn auth_middleware(
//     Extension(blacklist): Extension<TokenBlacklist>,
//     mut req: Request,
//     next: Next,
// ) -> impl IntoResponse {
//     let auth_header = extract_bearer_token(&req.headers());
//
//     if let Some(token) = auth_header {
//         // 检查黑名单
//         if blacklist.contains(token).await {
//             return (
//                 StatusCode::UNAUTHORIZED,
//                 Json(ErrorResponse {
//                     error: "token_revoked".into(),
//                     message: "Token has been revoked".into(),
//                 }),
//             ).into_response();
//         }
//
//         // 验证 Token
//         if let Ok(claims) = AuthService::validate_access_token(token) {
//             if claims.token_type == "access" {
//                 req.extensions_mut().insert(AuthUser {
//                     user_id: claims.user_id,
//                     username: claims.username,
//                 });
//             }
//         }
//     }
//
//     next.run(req).await
// }
//
// /// 可选认证中间件 - 不强制要求认证，但如果有 Token 则解析
// pub async fn optional_auth_middleware(
//     Extension(blacklist): Extension<TokenBlacklist>,
//     mut req: Request,
//     next: Next,
// ) -> impl IntoResponse {
//     let auth_header = extract_bearer_token(&req.headers());
//
//     if let Some(token) = auth_header {
//         if !blacklist.contains(token).await {
//             if let Ok(claims) = AuthService::validate_access_token(token) {
//                 if claims.token_type == "access" {
//                     req.extensions_mut().insert(AuthUser {
//                         user_id: claims.user_id,
//                         username: claims.username,
//                     });
//                 }
//             }
//         }
//     }
//
//     next.run(req).await
// }
//
// /// 提取 Bearer Token
// fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
//     headers
//         .get("authorization")
//         .and_then(|h| h.to_str().ok())
//         .and_then(|h| h.strip_prefix("Bearer "))
//         .map(|s| s.to_string())
// }