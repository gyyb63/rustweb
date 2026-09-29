use serde::{Deserialize, Serialize};
use axum::response::{IntoResponse, Response};
use axum::Json;
use sea_orm::IntoActiveValue;
pub mod jwt;

#[derive(Deserialize,Serialize)]
pub struct RAPI<T>
{
    code: Option<i32>,
    msg:Option<String>,
    data:Option<T>
}
impl<T:Serialize> IntoResponse for  RAPI<T>
{
    fn into_response(self) -> Response {
            Json(self).into_response()
    }
}
impl<T>  RAPI<T>
{
    pub fn err(msg:&str) -> RAPI<T> {
        Self{
            msg:Some(msg.to_string()),
            code:Some(500),
            data:None
        }
    }
    pub fn chenggon(data:T)->RAPI<T>
    {
        Self{
            msg:Some("成功".to_string()),
            data:Some(data),
            code:Some(200),
        }
    }
}