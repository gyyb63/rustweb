use axum::{
    extract::{Request, State},
    http::{header::AUTHORIZATION, StatusCode},
    middleware::Next,
    response::Response,
};
use std::sync::Arc;
use crate::state::AppState;
use crate::utils::jwt::{verify_token, Claims};

pub const PUBLIC_PATHS: &[&str] = &[
    "/api/v1/user/login",
    "/api/v1/user/register",
    "/docs",
    "/redoc",
    "/openapi.json",
    "/favicon.ico",
];

pub async fn auth_middleware(
    State(state): State<Arc<crate::state::AppState>>,
    mut request: axum::http::Request<axum::body::Body>,
    next: Next,
) -> Result<Response, (axum::http::StatusCode, String)> {
    let path = request.uri().path();
    let method = request.method().clone();
    
    if method == axum::http::Method::OPTIONS || PUBLIC_PATHS.contains(&path) {
        return Ok(next.run(request).await);
    }
    
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|h| h.to_str().ok())
        .ok_or((axum::http::StatusCode::UNAUTHORIZED, "缺少认证信息".to_string()))?;
    
    let token = auth_header
        .strip_prefix("Bearer ")
        .or_else(|| auth_header.strip_prefix("bearer "))
        .ok_or((axum::http::StatusCode::UNAUTHORIZED, "认证头格式错误".to_string()))?;
    
    let claims = crate::utils::jwt::verify_token(token)
        .map_err(|_| (axum::http::StatusCode::UNAUTHORIZED, "token 无效或已过期".to_string()))?;
    
    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}

pub async fn optional_auth(
    State(state): State<Arc<crate::state::AppState>>,
    mut request: axum::http::Request<axum::body::Body>,
    next: Next,
) -> Result<axum::response::Response, (axum::http::StatusCode, String)> {
    let path = request.uri().path();
    let method = request.method().clone();
    
    if method == axum::http::Method::OPTIONS || PUBLIC_PATHS.contains(&path) {
        return Ok(next.run(request).await);
    }
    
    if let Some(auth_header) = request.headers().get("Authorization").and_then(|h| h.to_str().ok()) {
        if let Some(token) = auth_header.strip_prefix("Bearer ").or_else(|| auth_header.strip_prefix("bearer ")) {
            if let Ok(claims) = crate::utils::jwt::verify_token(token) {
                request.extensions_mut().insert(claims);
            }
        }
    }
    
    Ok(next.run(request).await)
}