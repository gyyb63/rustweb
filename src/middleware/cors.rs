use axum::{
    http::{HeaderValue, Method},
    response::Response,
};
use tower_http::cors::{Any, CorsLayer};

pub fn cors_layer() -> CorsLayer {
    let cfg = crate::myconfig::get_config();
    
    let allow_origins: Vec<HeaderValue> = cfg.cors.allow_origins
        .iter()
        .filter_map(|o| HeaderValue::from_str(o).ok())
        .collect();
    
    let allow_methods: Vec<Method> = cfg.cors.allow_methods
        .iter()
        .filter_map(|m| m.parse().ok())
        .collect();
    
    let allow_headers: Vec<HeaderValue> = cfg.cors.allow_headers
        .iter()
        .filter_map(|h| HeaderValue::from_str(h).ok())
        .collect();

    CorsLayer::new()
        .allow_origin(if cfg.cors.allow_origins.contains(&"*".to_string()) {
            Any
        } else {
            allow_origins.into()
        })
        .allow_methods(allow_methods)
        .allow_headers(if cfg.cors.allow_headers.iter().any(|h| h == "*") {
            Any
        } else {
            allow_headers.into()
        })
        .allow_credentials(true)
        .max_age(std::time::Duration::from_secs(cfg.cors.max_age_sec))
}