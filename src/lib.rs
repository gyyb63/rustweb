//! 服务入口装配（库 crate 根模块）
//!
//! 这里没有业务逻辑，只做装配：读配置 → 初始化日志 → 连接数据库 → 建状态 → 装路由 → 起服务。

// ==================== 模块声明 ====================
// pub mod 可以让集成测试引用；mod 只在 crate 内部可见。
// 可见性不影响运行时行为。

/// 药材业务模块（路由前缀 `/api/herb`）
pub mod herb;

/// 拦截器模块（认证 / 鉴权 / 请求日志 / 统一错误）
pub mod interceptors;

/// 登录认证模块（路由前缀 `/auth`）
pub mod login;

/// 配置模块（config.yml < config.{env}.yml < 环境变量）
pub mod myconfig;

/// 通用工具模块（crate 内私有）
mod utils;

use axum::{middleware, Router};
use sea_orm::Database;

// 起别名，避免和局部变量混淆
use crate::herb::routes as herb_routes;
use crate::utils::{AppState, TokenBlacklist};

/// 启动 HTTP 服务（进程序入口）
///
/// 顺序：读配置 → 初始化日志 → 连数据库 → 建状态 → 装路由 → 监听端口。
/// 前五步任一失败都直接 panic，没有降级分支。
pub async fn run() {
    // 1. 配置：全局只加载一次（Lazy），后面拿到的是 &'static，可直接 clone 其中的 String
    let config = myconfig::get_config();

    // 2. 日志：要最早初始化，否则之前的日志会被丢弃
    config.logging.init();
    tracing::info!("日志初始化成功");

    // 3. 数据库：连不上直接 panic，无重试
    let db = Database::connect(&config.database.get_mysql().expect("连接错误了").url())
        .await
        .expect("数据库初始化失败");
    tracing::info!("数据库初始化成功");

    // 4. 全局状态：内部都是 Arc，clone 只是引用计数 +1，不复制数据
    //    所以登出写的黑名单和认证读的黑名单是同一份内存
    let state = AppState {
        db,
        token_blacklist: TokenBlacklist::default(),
    };

    // 5. 路由装配：两大组都用 nest 挂载，内层路径互不影响
    //    state.clone() 是为了让子模块能用 from_fn_with_state 取到 AppState
    //    最后 with_state 把状态灌进去，变成 Router<()> 才能交给 axum::serve
    let app = Router::new()
        .nest("/auth", login::routes(state.clone()))
        .nest("/api/herb", herb_routes(state.clone()))
        // 全局唯一的 layer：请求日志。认证和权限不在这里，挂在各业务路由组内部
        .layer(middleware::from_fn(interceptors::response::request_logger))
        .with_state(state);

    // 6. 监听：地址来自 config.yml 的 server.host / server.port（默认 127.0.0.1:8080）
    //    只监听本机，外部访问需改成 0.0.0.0；端口被占用会 panic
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
