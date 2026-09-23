use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Serialize, Serializer};
use serde::ser::SerializeStruct;

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub code: u16,
    pub msg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self { code: 200, msg: "成功".into(), data: Some(data) }
    }

    pub fn success_with_msg(msg: String, data: T) -> Self {
        Self { code: 200, msg, data: Some(data) }
    }

    pub fn empty(msg: String) -> ApiResponse<()> {
        ApiResponse { code: 200, msg, data: None }
    }

    pub fn error(code: u16, msg: String) -> ApiResponse<()> {
        ApiResponse { code, msg, data: None }
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> axum::response::Response {
        let status = match self.code {
            200 => StatusCode::OK,
            400 => StatusCode::BAD_REQUEST,
            401 => StatusCode::UNAUTHORIZED,
            403 => StatusCode::FORBIDDEN,
            404 => StatusCode::NOT_FOUND,
            409 => StatusCode::CONFLICT,
            422 => StatusCode::UNPROCESSABLE_ENTITY,
            429 => StatusCode::TOO_MANY_REQUESTS,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (axum::http::StatusCode::from_u16(self.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), axum::Json(self)).into_response()
    }
}

impl IntoResponse for ApiResponse<()> {
    fn into_response(self) -> axum::response::Response {
        let status = match self.code {
            200 => StatusCode::OK,
            400 => StatusCode::BAD_REQUEST,
            401 => StatusCode::UNAUTHORIZED,
            403 => StatusCode::FORBIDDEN,
            404 => StatusCode::NOT_FOUND,
            409 => StatusCode::CONFLICT,
            422 => StatusCode::UNPROCESSABLE_ENTITY,
            429 => StatusCode::TOO_MANY_REQUESTS,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (axum::http::StatusCode::from_u16(self.code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR), axum::Json(self)).into_response()
    }
}

pub fn ok<T: Serialize>(data: T) -> impl IntoResponse {
    ApiResponse::success(data)
}

pub fn ok_msg<T: Serialize>(msg: String, data: T) -> impl IntoResponse {
    ApiResponse::success_with_msg(msg, data)
}

pub fn ok_empty(msg: String) -> impl IntoResponse {
    ApiResponse::empty(msg)
}

pub fn err(code: u16, msg: String) -> impl IntoResponse {
    ApiResponse::error(code, msg)
}