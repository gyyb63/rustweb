//! 响应侧·请求日志拦截器
//!
//! 记录每个请求的方法、路径、状态码与耗时，便于观测与排查。

use std::time::Instant;

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

/// 请求日志拦截器（响应侧）
///
/// 请求到达时记录开始时间，下游处理完成后记录方法/路径/状态码/耗时，
/// 并原样透传响应（不做任何修改）。
///
/// - req: 原始请求
/// - next: 下游处理器（整个路由层）
/// - 返回: 下游构造的响应（原样透传）
pub async fn request_logger(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let start = Instant::now();

    let response = next.run(req).await;

    tracing::info!(
        method = %method,
        path = %uri.path(),
        status = response.status().as_u16(),
        elapsed_ms = start.elapsed().as_millis() as u64,
        "HTTP 请求处理完成"
    );

    response
}