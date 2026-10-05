//! 服务入口装配
//!
//! 负责: 加载配置 → 初始化日志 → 连接数据库 → 构建应用状态与路由 → 启动 HTTP 服务。

pub mod herb;
pub mod interceptors;
pub mod login;
pub mod myconfig;
mod utils;

use axum::{middleware, Router};
use sea_orm::Database;

use crate::herb::routes as herb_routes;
use crate::utils::{AppState, TokenBlacklist};

/// 启动 HTTP 服务
///
/// 加载配置并初始化日志、连接 MySQL、构建全局状态（数据库连接 + 令牌黑名单）、
/// 装配路由与拦截器后绑定监听端口接受请求。
pub async fn run() {
    let config = myconfig::get_config();
    config.logging.init(); // 初始化日志记录器
    tracing::info!("日志初始化成功");

    // 连接 MySQL 数据库（连接参数来自 config.yml 的 database.mysql 节）
    let db = Database::connect(&config.database.get_mysql().expect("连接错误了").url())
        .await
        .expect("数据库初始化失败");
    tracing::info!("数据库初始化成功");

    // 构建全局应用状态（数据库连接 + 登出令牌黑名单）
    let state = AppState {
        db,
        token_blacklist: TokenBlacklist::default(),
    };

    let app = Router::new()
        .nest("/auth", login::routes(state.clone()))
        .nest("/api/herb", herb_routes(state.clone()))
        // 全局响应日志拦截器（请求方法/路径/状态码/耗时）
        .layer(middleware::from_fn(interceptors::response::request_logger))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.get_host(),
        config.server.get_port()
    ))
    .await
    .unwrap();
    axum::serve(listener, app).await.unwrap();
}

