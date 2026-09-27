pub mod myconfig;
pub mod login;
mod utils;

use std::collections::HashMap;
use axum::{routing::get, Json, Router};
use axum::extract::Multipart;
use axum::response::IntoResponse;
use sea_query::Iden;
use crate::login::model::UserResponse;
use crate::login::service::{chuli, kaishi};
use crate::utils::RAPI;
// use sea_orm::Database;
// use crate::login::handler::AppState;

pub async fn run() {
    let config = myconfig::get_config();
    
    // let db = Database::connect(&config.database.url)
    //     .await
    //     .expect("Failed to connect to database");
    
    // let state = AppState { db };
    
    let app = Router::new()
        .route("/", get(imagea1))
        .nest("/auth", login::routes());

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.server.get_host(), config.server.get_port()))
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn imagea1()->RAPI<Vec<UserResponse>>
{
    println!("你好，推出");
    return RAPI::chenggon(kaishi().await);
}