use axum::extract::{Multipart, Path, Query, State};
use axum::response::Json;
use axum::response::{Html, IntoResponse};
use std::ffi::c_float;
use std::fmt::format;
// use sea_query::{Iden, SqlWriter};
use crate::login::model::{AuthResponse, LoginRequest, RefreshRequest, UserResponse};
use crate::login::service::login_service;
use crate::utils::{AppState, RAPI};

//登录请求
pub async fn login(
    State(state): State<AppState>,
    Json(data): Json<LoginRequest>,
) -> RAPI<(RefreshRequest, UserResponse)> {
    tracing::info!("登录请求");
    RAPI::chenggon(login_service(&state.db, data).await)
}
// pub async fn register(Json(data):Json<LoginRequest>) ->RAPI<(UserResponse,RefreshRequest)>
// {
//     tracing::info!("注册请求");
//     RAPI::chenggon(login_service(data).await)
// }
