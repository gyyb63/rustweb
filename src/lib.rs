pub mod myconfig;

use axum::{routing::get, Router};

pub async fn run() {
    let configtmp=myconfig::get_config();
    let app: Router = Router::new().route("/", get(|| async { "Hello, World!" }));

    let listener = tokio::net::TcpListener::bind(format!("{}:{}",configtmp.server.get_host(),configtmp.server.get_port())).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}