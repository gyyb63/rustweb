use axum::{
    http::Request,
    middleware::Next,
    response::Response,
};
use std::time::Instant;
use tracing::{info, warn};

pub async fn logging_middleware<B>(request: Request<B>, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = Instant::now();
    
    let response = next.run(request).await;
    
    let latency = start.elapsed();
    let status = response.status();
    
    if status.is_server_error() {
        warn!(method = %method, uri = %uri, status = %status, latency = ?latency, "Server error");
    } else if status.is_client_error() {
        warn!(method = %method, uri = %uri, status = %status, latency = ?latency, "Client error");
    } else {
        info!(method = %method, uri = %uri, status = %status, latency = ?latency);
    }
    
    response
}

pub fn metrics_middleware<B>(request: Request<B>, next: Next) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();
    let start = Instant::now();
    
    let response = next.run(request).await;
    
    let latency = start.elapsed();
    let status = response.status();
    
    crate::metrics::record(&method, &uri, latency, status);
    
    response
}