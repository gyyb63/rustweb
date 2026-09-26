pub mod myconfig;
pub mod login;

use axum::{routing::get, Router};
// use sea_orm::Database;
// use crate::login::handler::AppState;

pub async fn run() {
    let config = myconfig::get_config();
    
    // let db = Database::connect(&config.database.url)
    //     .await
    //     .expect("Failed to connect to database");
    
    // let state = AppState { db };
    
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .nest("/auth", login::routes());

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.server.get_host(), config.server.get_port()))
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}