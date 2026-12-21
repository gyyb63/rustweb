//! 服务入口装配（库 crate 根模块）
//!
//! 这里没有业务逻辑，只做装配：读配置 → 初始化日志 → 连接数据库 → 建状态 → 起服务。
//! 路由装配在 `app::build_router()`，业务模块在 `modules/`。

// ==================== 模块声明 ====================
// pub mod 可以让集成测试引用；mod 只在 crate 内部可见。

/// 应用路由装配
pub mod app;

/// 配置模块（config.yml.bak < config.{env}.yml < 环境变量）
pub mod config;

/// HTTP 中间件（认证 / 权限 / 请求日志）
pub mod middleware;

/// 聊天室模块（WebSocket 实时消息 + 历史查询）
pub mod chat;

/// 业务模块（认证 / 药材）
pub mod modules;

/// 共享内核（统一响应、错误、状态、JWT、分页）
pub mod shared;

///数据库表格
pub mod db;

use sea_orm::Database;

use crate::shared::{AppState, ChatHub, LoginGuard, TokenBlacklist};

/// 启动 HTTP 服务（进程序入口）
///
/// 顺序：读配置 → 初始化日志 → 连数据库 → 建状态 → 装配路由 → 监听端口。
/// 前四步任一失败都直接 panic，没有降级分支。
pub async fn run() {
    // 1. 配置：全局只加载一次（Lazy），后面拿到的是 &'static
    let config = config::get_config();
    // 1.1 JWT 安全校验：密钥过短或生产环境仍用默认密钥时直接拒绝启动
    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
    config
        .get_jwt_config()
        .validate(&app_env)
        .unwrap_or_else(|e| panic!("JWT 配置不安全: {}", e));

    // 2. 日志：要最早初始化，否则之前的日志会被丢弃
    config.logging.init();
    tracing::info!("日志初始化成功");
    // config::AppConfig::load1();
    // 3. 数据库：连不上直接 panic，无重试
    let db = Database::connect(&config.database.get_mysql().expect("连接错误了").url())
        .await
        .expect("数据库初始化失败");
    tracing::info!("数据库初始化成功");

    // 4. 全局状态：内部都是 Arc，clone 只是引用计数 +1
    let security = config.get_security_config();
    let state = AppState {
        db,
        token_blacklist: TokenBlacklist::default(),
        login_guard: LoginGuard::new(
            security.get_login_max_failures(),
            security.get_login_lockout_seconds(),
        ),
        chat_hub: ChatHub::new(),
    };

    // 5. 路由装配：业务模块与中间件在 app.rs 中统一挂载
    let app = app::build_router(state);

    // 6. 监听：地址来自 config.yml.bak 的 server.host / server.port（默认 127.0.0.1:8080）
    let listener = tokio::net::TcpListener::bind(format!(
        "{}:{}",
        config.server.get_host(),
        config.server.get_port()
    ))
    .await
    .unwrap();

    // 启动服务，未做优雅停机
    axum::serve(listener, app).await.unwrap();
}
