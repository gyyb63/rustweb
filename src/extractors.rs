use axum::{
    async_trait,
    extract::{FromRequestParts, Query, State},
    http::{request::Parts, StatusCode},
    Extension,
};
use std::sync::Arc;
use crate::state::AppState;
use crate::utils::jwt::Claims;
use crate::error::AppError;
use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Clone)]
pub struct CurrentUser(pub Claims);

#[async_trait]
impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<crate::utils::jwt::Claims>()
            .cloned()
            .map(CurrentUser)
            .ok_or_else(|| AppError::Unauthorized("未认证".into()))
    }
}

#[derive(Debug, Clone)]
pub struct OptionalUser(pub Option<Claims>);

#[async_trait]
impl<S> FromRequestParts<S> for OptionalUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(OptionalUser(parts.extensions.get::<crate::utils::jwt::Claims>().cloned()))
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct PaginationParams {
    #[serde(default = "default_page")]
    #[validate(range(min = 1))]
    pub page: u32,
    
    #[serde(default = "default_page_size")]
    #[validate(range(min = 1, max = 100))]
    pub page_size: u32,
    
    pub keyword: Option<String>,
}

fn default_page() -> u32 { 1 }
fn default_page_size() -> u32 { 20 }

impl PaginationParams {
    pub fn offset(&self) -> u64 {
        ((self.page.max(1) - 1) as u64) * (self.page_size.max(1) as u64)
    }
    
    pub fn limit(&self) -> u64 {
        self.page_size.max(1).min(100) as u64
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct IdParam {
    #[validate(range(min = 1))]
    pub id: i32,
}